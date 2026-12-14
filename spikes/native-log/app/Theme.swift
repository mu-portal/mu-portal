import AppKit
import CoreText

/// The colors of the brand palette (`docs/brand/src/palette.json`, dark) and the font.
enum Theme {
    static func hex(_ value: String) -> NSColor {
        let digits = value.hasPrefix("#") ? String(value.dropFirst()) : value
        let number = UInt32(digits, radix: 16) ?? 0
        return NSColor(
            srgbRed: CGFloat((number >> 16) & 0xff) / 255,
            green: CGFloat((number >> 8) & 0xff) / 255,
            blue: CGFloat(number & 0xff) / 255,
            alpha: 1)
    }

    static let background = hex("#17141f")  // black
    static let foreground = hex("#efe6d6")  // gray-1

    /// The 16 named colors from the brand tokens. The palette has no cyan: cyan is the mean of
    /// green and blue, an invention of the spike.
    static let ansiHex: [String] = [
        "#342c42", "#e86a7e", "#7cc48a", "#e8a54a", "#6aa0d8", "#b48ce0", "#73b2b1", "#ddd2c0",
        "#6c6277", "#f8cdd6", "#cdebd2", "#f7d7a5", "#c9ddf2", "#e6d6f7", "#cbe4e2", "#fbf5ea",
    ]
    static let ansiNames = [
        "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
        "bright black", "bright red", "bright green", "bright yellow", "bright blue",
        "bright magenta", "bright cyan", "bright white",
    ]
    static let ansi: [NSColor] = ansiHex.map(hex)

    static func indexed(_ index: UInt8) -> NSColor {
        let i = Int(index)
        if i < 16 { return ansi[i] }
        if i < 232 {
            let n = i - 16
            let level = { (v: Int) -> CGFloat in v == 0 ? 0 : CGFloat(55 + v * 40) / 255 }
            return NSColor(srgbRed: level(n / 36), green: level((n / 6) % 6), blue: level(n % 6), alpha: 1)
        }
        let gray = CGFloat(8 + (i - 232) * 10) / 255
        return NSColor(srgbRed: gray, green: gray, blue: gray, alpha: 1)
    }

    static func color(_ color: Color) -> NSColor? {
        switch color {
        case .default: return nil
        case let .named(index): return ansi[Int(index) & 15]
        case let .indexed(index): return indexed(index)
        case let .rgb(r, g, b):
            return NSColor(srgbRed: CGFloat(r) / 255, green: CGFloat(g) / 255, blue: CGFloat(b) / 255, alpha: 1)
        }
    }

    static func registerBrandFont() {
        if let url = Bundle.main.url(forResource: "JetBrainsMono-Regular", withExtension: "ttf") {
            CTFontManagerRegisterFontsForURL(url as CFURL, .process, nil)
        }
    }

    /// The font by its name in the scenario: `jetbrains`, `menlo` or `sfmono`.
    static func font(_ name: String, size: CGFloat) -> NSFont {
        switch name {
        case "menlo": return NSFont(name: "Menlo-Regular", size: size)!
        case "sfmono": return NSFont.monospacedSystemFont(ofSize: size, weight: .regular)
        default: return NSFont(name: "JetBrainsMono-Regular", size: size) ?? NSFont.monospacedSystemFont(ofSize: size, weight: .regular)
        }
    }

    /// The relative luminance and the contrast ratio of WCAG 2.
    static func luminance(_ color: NSColor) -> Double {
        let c = color.usingColorSpace(.sRGB)!
        func channel(_ v: CGFloat) -> Double {
            let v = Double(v)
            return v <= 0.04045 ? v / 12.92 : pow((v + 0.055) / 1.055, 2.4)
        }
        return 0.2126 * channel(c.redComponent) + 0.7152 * channel(c.greenComponent) + 0.0722 * channel(c.blueComponent)
    }

    static func contrast(_ a: NSColor, _ b: NSColor) -> Double {
        let (la, lb) = (luminance(a), luminance(b))
        return (max(la, lb) + 0.05) / (min(la, lb) + 0.05)
    }
}

/// Builds the attributed text of lines.
final class Styler {
    let font: NSFont
    let bold: NSFont
    let italic: NSFont
    let boldItalic: NSFont
    /// The advance of one cell: the width of `0`.
    let cell: CGFloat
    /// Make each grapheme that is not ASCII take its cells exactly, with a kern.
    var snap: Bool
    /// One line height for every line, whatever font a fallback brings.
    var lineHeight: CGFloat?
    private var advances: [String: CGFloat] = [:]
    private let base: [NSAttributedString.Key: Any]

    init(font: NSFont, snap: Bool) {
        self.font = font
        let manager = NSFontManager.shared
        bold = manager.convert(font, toHaveTrait: .boldFontMask)
        italic = manager.convert(font, toHaveTrait: .italicFontMask)
        boldItalic = manager.convert(bold, toHaveTrait: .italicFontMask)
        self.snap = snap
        let probe = NSAttributedString(string: String(repeating: "0", count: 100), attributes: [.font: font])
        let line = CTLineCreateWithAttributedString(probe)
        cell = CGFloat(CTLineGetTypographicBounds(line, nil, nil, nil)) / 100
        base = [.font: font, .foregroundColor: Theme.foreground]
    }

    /// The width of `grapheme` as the text system sets it, with its font fallback.
    func advance(_ grapheme: String) -> CGFloat {
        if let known = advances[grapheme] { return known }
        let line = CTLineCreateWithAttributedString(NSAttributedString(string: grapheme, attributes: [.font: font]))
        let width = CGFloat(CTLineGetTypographicBounds(line, nil, nil, nil))
        advances[grapheme] = width
        return width
    }

    /// Where the kern of a cluster goes: on `all` its units, its `last` unit or its `first` unit.
    /// Only `all` lines up every border: TextKit 2 moves the text wrongly for the other two when
    /// the cluster has more than one unit.
    static let kernAt = ProcessInfo.processInfo.environment["NLOG_kernat"] ?? "all"

    func attributed(_ lines: [Line]) -> NSMutableAttributedString {
        let out = NSMutableAttributedString()
        out.beginEditing()
        for line in lines {
            append(line, to: out)
        }
        out.endEditing()
        return out
    }

    /// The height of one text line, for image lines.
    lazy var textLineHeight: CGFloat = lineHeight ?? NSLayoutManager().defaultLineHeight(for: font)

    func append(_ line: Line, to out: NSMutableAttributedString) {
        let offset = out.length
        if ImageLine.enabled, let image = ImageLine.parse(line.text) {
            out.append(ImageLine.attachment(rows: image.rows, columns: image.columns, url: image.url, cell: cell, lineHeight: textLineHeight))
            out.append(NSAttributedString(string: "\n", attributes: base))
            return
        }
        out.append(NSAttributedString(string: line.text + "\n", attributes: base))
        if let lineHeight {
            let paragraph = NSMutableParagraphStyle()
            paragraph.minimumLineHeight = lineHeight
            paragraph.maximumLineHeight = lineHeight
            out.addAttribute(.paragraphStyle, value: paragraph, range: NSRange(location: offset, length: out.length - offset))
        }
        for run in line.runs {
            let range = NSRange(location: offset + Int(run.start), length: Int(run.length))
            apply(run.style, range: range, to: out)
        }
        if snap && !line.clusters.isEmpty {
            let text = line.text as NSString
            for cluster in line.clusters {
                let range = NSRange(location: Int(cluster.start), length: Int(cluster.length))
                guard range.location + range.length <= text.length else { continue }
                let grapheme = text.substring(with: range)
                let target = CGFloat(cluster.cells) * cell
                let kern = target - advance(grapheme)
                if abs(kern) > 0.01 {
                    let at: NSRange
                    switch Styler.kernAt {
                    case "first": at = NSRange(location: offset + range.location, length: 1)
                    case "all": at = NSRange(location: offset + range.location, length: range.length)
                    default: at = NSRange(location: offset + range.location + range.length - 1, length: 1)
                    }
                    out.addAttribute(.kern, value: kern, range: at)
                }
            }
        }
    }

    private func apply(_ style: Style, range: NSRange, to out: NSMutableAttributedString) {
        var fg = Theme.color(style.fg) ?? Theme.foreground
        var bg = Theme.color(style.bg)
        let flags = style.flags
        if flags & 32 != 0 {  // inverse
            let swapped = bg ?? Theme.background
            bg = fg
            fg = swapped
        }
        if flags & 2 != 0 { fg = fg.withAlphaComponent(0.6) }  // dim
        if flags & 64 != 0 { fg = .clear }  // hidden
        out.addAttribute(.foregroundColor, value: fg, range: range)
        if let bg { out.addAttribute(.backgroundColor, value: bg, range: range) }
        let isBold = flags & 1 != 0
        let isItalic = flags & 4 != 0
        if isBold || isItalic {
            out.addAttribute(.font, value: isBold && isItalic ? boldItalic : (isBold ? bold : italic), range: range)
        }
        if flags & 8 != 0 { out.addAttribute(.underlineStyle, value: NSUnderlineStyle.single.rawValue, range: range) }
        if flags & 128 != 0 { out.addAttribute(.strikethroughStyle, value: NSUnderlineStyle.single.rawValue, range: range) }
    }
}
