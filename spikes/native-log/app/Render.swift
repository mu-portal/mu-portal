import AppKit

/// The render check: the columns of each grapheme and the style of each SGR case, by program.
extension App {
    /// The color and traits that a part must have, from its SGR value and the theme of the app.
    struct Expected {
        var fg: NSColor
        var bg: NSColor?
        var bold: Bool
        var italic: Bool
        var underline: Bool
        var strike: Bool
    }

    static func sgrColor(_ value: String) -> NSColor? {
        let parts = value.split(separator: ":", maxSplits: 1).map(String.init)
        guard parts.count == 2 else { return nil }
        switch parts[0] {
        case "named": return Theme.ansi[Int(parts[1])!]
        case "indexed": return Theme.indexed(UInt8(parts[1])!)
        case "rgb":
            let v = parts[1].split(separator: ",").map { CGFloat(Int($0)!) / 255 }
            return NSColor(srgbRed: v[0], green: v[1], blue: v[2], alpha: 1)
        default: return nil
        }
    }

    static func expected(fg: String, bg: String, flags: Int) -> Expected {
        var fore = sgrColor(fg) ?? Theme.foreground
        var back = sgrColor(bg)
        if flags & 32 != 0 {
            let swapped = back ?? Theme.background
            back = fore
            fore = swapped
        }
        if flags & 2 != 0 { fore = fore.withAlphaComponent(0.6) }
        return Expected(fg: fore, bg: back, bold: flags & 1 != 0, italic: flags & 4 != 0,
                        underline: flags & 8 != 0, strike: flags & 128 != 0)
    }

    static func same(_ a: NSColor?, _ b: NSColor?) -> Bool {
        guard let a, let b else { return a == nil && b == nil }
        guard let x = a.usingColorSpace(.sRGB), let y = b.usingColorSpace(.sRGB) else { return false }
        return abs(x.redComponent - y.redComponent) < 0.002 && abs(x.greenComponent - y.greenComponent) < 0.002
            && abs(x.blueComponent - y.blueComponent) < 0.002 && abs(x.alphaComponent - y.alphaComponent) < 0.002
    }

    func render() {
        let cases = try! JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: env["NLOG_expect"]!))) as! [String: Any]
        let sgrCases = cases["sgr"] as! [[String: Any]]
        let rows = tagged { $0.hasPrefix("render:") }
        window.setContentSize(NSSize(width: 900, height: 1300))

        // Colors and traits.
        pane.styler = Styler(font: Theme.font("jetbrains", size: 13), snap: true)
        pane.show(rows)
        window.displayIfNeeded()
        shot("render-sgr")
        let storage = pane.textStorage
        let all = storage.string as NSString
        var sgrResults: [[String: Any]] = []
        var sgrFailed = 0
        for item in sgrCases {
            let name = item["name"] as! String
            let prefix = "render:\(name) "
            let start = all.range(of: "\n" + prefix).location
            let lineStart = start == NSNotFound ? (all.hasPrefix(prefix) ? 0 : NSNotFound) : start + 1
            guard lineStart != NSNotFound else {
                sgrResults.append(["name": name, "ok": false, "why": "line not found"])
                sgrFailed += 1
                continue
            }
            var at = lineStart + (prefix as NSString).length
            var problems: [String] = []
            for part in item["parts"] as! [[String: Any]] {
                let text = part["text"] as! String
                let length = (text as NSString).length
                let want = App.expected(fg: part["fg"] as! String, bg: part["bg"] as! String, flags: part["flags"] as! Int)
                var effective = NSRange()
                let attrs = storage.attributes(at: at, longestEffectiveRange: &effective, in: NSRange(location: at, length: length))
                if effective.length < length { problems.append("\(text): style changes inside the part") }
                let font = attrs[.font] as? NSFont
                let traits = font.map { NSFontManager.shared.traits(of: $0) } ?? []
                let got = Expected(
                    fg: attrs[.foregroundColor] as? NSColor ?? .clear, bg: attrs[.backgroundColor] as? NSColor,
                    bold: traits.contains(.boldFontMask), italic: traits.contains(.italicFontMask),
                    underline: (attrs[.underlineStyle] as? Int ?? 0) != 0, strike: (attrs[.strikethroughStyle] as? Int ?? 0) != 0)
                if !App.same(got.fg, want.fg) { problems.append("\(text): foreground") }
                if !App.same(got.bg, want.bg) { problems.append("\(text): background") }
                if got.bold != want.bold { problems.append("\(text): bold") }
                if got.italic != want.italic { problems.append("\(text): italic") }
                if got.underline != want.underline { problems.append("\(text): underline") }
                if got.strike != want.strike { problems.append("\(text): strikethrough") }
                at += length
            }
            if !problems.isEmpty { sgrFailed += 1 }
            sgrResults.append(["name": name, "ok": problems.isEmpty, "problems": problems])
        }
        results["sgr_cases"] = sgrCases.count
        results["sgr_failed"] = sgrFailed
        results["sgr"] = sgrResults

        // Columns, borders and line heights.
        let columnRows = rows.filter { $0.text.hasPrefix("render:cols-") }
        var configs: [[String: Any]] = []
        for fontName in ["jetbrains", "menlo", "sfmono"] {
            let font = Theme.font(fontName, size: 13)
            let reference = Styler(font: font, snap: false)
            for (fix, snap, fixed) in [("none", false, false), ("kern", true, false), ("kern+height", true, true)] {
                let styler = Styler(font: font, snap: snap)
                pane.styler = styler
                pane.show(columnRows)
                let manager = pane.textView.textLayoutManager!
                manager.ensureLayout(for: manager.documentRange)
                // The line height of the ASCII row, before any fix.
                let asciiHeight = fragmentHeight(at: 0, manager)
                if fixed {
                    styler.lineHeight = asciiHeight
                    pane.show(columnRows)
                    manager.ensureLayout(for: manager.documentRange)
                }
                window.displayIfNeeded()
                var offset = 0
                var rowResults: [[String: Any]] = []
                var offGraphemes = 0
                var offBorders = 0
                var tallRows = 0
                for row in columnRows {
                    let text = row.text as NSString
                    let x0 = x(at: offset, manager)
                    let height = fragmentHeight(at: offset, manager)
                    var column = 0
                    var unit = 0
                    var off: [[String: Any]] = []
                    var borders: [Double] = []
                    var clusters = row.clusters.makeIterator()
                    var next = clusters.next()
                    while unit < text.length {
                        let length: Int
                        let cells: Int
                        if let cluster = next, Int(cluster.start) == unit {
                            length = Int(cluster.length)
                            cells = Int(cluster.cells)
                            next = clusters.next()
                        } else {
                            length = 1
                            cells = 1
                        }
                        let grapheme = text.substring(with: NSRange(location: unit, length: length))
                        let dx = Double(x(at: offset + unit, manager) - x0 - CGFloat(column) * reference.cell)
                        if grapheme == "│" {
                            borders.append((dx * 100).rounded() / 100)
                        } else if abs(dx) > 0.5 {
                            off.append(["grapheme": grapheme, "column": column, "dx_pt": (dx * 100).rounded() / 100])
                        }
                        column += cells
                        unit += length
                    }
                    let badBorder = borders.contains { abs($0) > 0.5 }
                    offGraphemes += off.count
                    if badBorder { offBorders += 1 }
                    if abs(height - asciiHeight) > 0.25 { tallRows += 1 }
                    rowResults.append([
                        "row": text.components(separatedBy: " ").first ?? "",
                        "off": off, "border_dx_pt": borders, "border_ok": !badBorder,
                        "height_pt": Double(height),
                    ])
                    offset += text.length + 1
                }
                configs.append([
                    "font": fontName, "fix": fix, "cell_pt": Double(reference.cell),
                    "ascii_line_height_pt": Double(asciiHeight),
                    "graphemes_off": offGraphemes, "rows_with_border_off": offBorders,
                    "rows_with_other_height": tallRows, "rows": rowResults,
                ])
                shot("render-cols-\(fontName)-\(fix)")
            }
        }
        results["columns"] = configs
        finish()
    }

    func fragmentHeight(at offset: Int, _ manager: NSTextLayoutManager) -> CGFloat {
        let location = manager.location(manager.documentRange.location, offsetBy: offset)!
        // The first line fragment: the last fragment of a text also holds the empty line after
        // the final line break.
        return manager.textLayoutFragment(for: location)?.textLineFragments.first?.typographicBounds.height ?? 0
    }
}
