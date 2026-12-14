import AppKit
import QuartzCore

// MARK: Measures

/// The time since the process started, in ms.
func msSinceStart() -> Double {
    var info = kinfo_proc()
    var size = MemoryLayout<kinfo_proc>.stride
    var mib: [Int32] = [CTL_KERN, KERN_PROC, KERN_PROC_PID, getpid()]
    sysctl(&mib, 4, &info, &size, nil, 0)
    let start = info.kp_proc.p_un.__p_starttime
    let started = Double(start.tv_sec) + Double(start.tv_usec) / 1e6
    return (Date().timeIntervalSince1970 - started) * 1000
}

/// The memory of the process as Activity Monitor shows it, in MB.
func footprintMB() -> Double {
    var info = task_vm_info_data_t()
    var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<natural_t>.size)
    let result = withUnsafeMutablePointer(to: &info) {
        $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
            task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
        }
    }
    return result == KERN_SUCCESS ? Double(info.phys_footprint) / 1_048_576 : -1
}

/// The CPU time of the process, in seconds.
func cpuSeconds() -> Double {
    var usage = rusage()
    getrusage(RUSAGE_SELF, &usage)
    func seconds(_ t: timeval) -> Double { Double(t.tv_sec) + Double(t.tv_usec) / 1e6 }
    return seconds(usage.ru_utime) + seconds(usage.ru_stime)
}

/// The highest footprint of the process so far, in MB.
func peakFootprintMB() -> Double {
    var info = task_vm_info_data_t()
    var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<natural_t>.size)
    let result = withUnsafeMutablePointer(to: &info) {
        $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
            task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
        }
    }
    return result == KERN_SUCCESS ? Double(info.ledger_phys_footprint_peak) / 1_048_576 : -1
}

func nowMs() -> Double { Date().timeIntervalSince1970 * 1000 }

func percentile(_ values: [Double], _ p: Double) -> Double {
    guard !values.isEmpty else { return 0 }
    let sorted = values.sorted()
    let index = min(sorted.count - 1, Int((Double(sorted.count - 1) * p).rounded()))
    return sorted[index]
}

func summary(_ values: [Double]) -> [String: Double] {
    [
        "count": Double(values.count),
        "p50": percentile(values, 0.5), "p95": percentile(values, 0.95),
        "p99": percentile(values, 0.99), "max": values.max() ?? 0,
        "mean": values.isEmpty ? 0 : values.reduce(0, +) / Double(values.count),
    ]
}

/// The intervals between the frames of the display link. A main thread that is busy delays the
/// next callback, so a long interval is a frame that the window could not draw in time.
final class FrameMeter: NSObject {
    private var link: CADisplayLink?
    private var stamps: [CFTimeInterval] = []
    private var nominal: CFTimeInterval = 1.0 / 60

    func start(on view: NSView) {
        stamps = []
        link = view.displayLink(target: self, selector: #selector(tick(_:)))
        link?.add(to: .main, forMode: .common)
    }

    @objc private func tick(_ link: CADisplayLink) {
        stamps.append(link.timestamp)
        nominal = link.targetTimestamp - link.timestamp
    }

    func stop() -> [String: Any] {
        link?.invalidate()
        link = nil
        let intervals = zip(stamps.dropFirst(), stamps).map { ($0 - $1) * 1000 }
        let nominalMs = nominal * 1000
        let late = intervals.filter { $0 > nominalMs * 1.5 }
        return [
            "frames": intervals.count,
            "nominal_ms": nominalMs,
            "interval_ms": summary(intervals),
            "late_frames": late.count,
            "late_share": intervals.isEmpty ? 0 : Double(late.count) / Double(intervals.count),
            "longest_ms": intervals.max() ?? 0,
        ]
    }
}

// MARK: App

@main
final class App: NSObject, NSApplicationDelegate {
    static func main() {
        let app = NSApplication.shared
        let delegate = App()
        app.delegate = delegate
        app.setActivationPolicy(.regular)
        app.run()
    }

    let env = ProcessInfo.processInfo.environment
    var window: NSWindow!
    var pane: LogPane!
    var results: [String: Any] = [:]
    let meter = FrameMeter()

    var scenario: String { env["NLOG_SCENARIO"] ?? "open" }
    var storage: Storage { Storage(rawValue: env["NLOG_storage"] ?? "full") ?? .full }

    func applicationDidFinishLaunching(_ notification: Notification) {
        results["launched_ms"] = msSinceStart()
        results["scenario"] = scenario
        results["storage"] = storage.rawValue
        Theme.registerBrandFont()
        let width = CGFloat(Double(env["NLOG_width"] ?? "") ?? 1000)
        let frame = NSRect(x: 80, y: 80, width: width, height: 700)
        window = NSWindow(contentRect: frame, styleMask: [.titled, .resizable, .closable], backing: .buffered, defer: false)
        window.title = "mu log spike"
        let font = Theme.font(env["NLOG_font"] ?? "jetbrains", size: 13)
        pane = LogPane(storage: storage, styler: Styler(font: font, snap: env["NLOG_snap"] != "0"), frame: window.contentView!.bounds)
        window.contentView!.addSubview(pane.scrollView)
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
        if env["NLOG_sample"] == "1" {
            Timer.scheduledTimer(withTimeInterval: 0.05, repeats: true) { [self] _ in
                samples.append([(msSinceStart()).rounded(), (footprintMB() * 10).rounded() / 10])
            }
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + 300) { [self] in
            results["error"] = "timeout"
            finish()
        }
        switch scenario {
        case "open": open(then: finish)
        case "rate": open(then: rate)
        case "align": open(then: align)
        case "wide": open(then: wide)
        case "sgr": open(then: sgr)
        case "a11y": open(then: a11y)
        case "render": open(then: render)
        case "images": open(then: images)
        case "empty":
            // The window alone, with no core and no text, for the base memory of AppKit. With
            // NLOG_text=1, a TextKit 2 text view with one word.
            pane.scrollView.removeFromSuperview()
            if env["NLOG_core"] == "1" {
                pane.start(socket: env["NLOG_SOCKET"]!, world: env["NLOG_WORLD"]!, coalesceMs: 16)
            }
            if env["NLOG_text"] == "1" {
                let view = NSTextView(usingTextLayoutManager: true)
                view.frame = window.contentView!.bounds
                view.string = "hello"
                view.font = Theme.font("jetbrains", size: 13)
                window.contentView!.addSubview(view)
            } else if env["NLOG_text"] == "pane" {
                window.contentView!.addSubview(pane.scrollView)
                let mark = env["NLOG_mark"] ?? ""
                let delay = Double(env["NLOG_delay"] ?? "0") ?? 0
                DispatchQueue.main.asyncAfter(deadline: .now() + delay) { [self] in
                    pane.show((0..<(Int(env["NLOG_count"] ?? "2000") ?? 2000)).map { Line(number: UInt64($0), text: "plain line \($0) of the log\(mark)", runs: [], clusters: []) })
                    switch env["NLOG_how"] ?? "end" {
                    case "none": break
                    case "clip":
                        pane.textView.layoutSubtreeIfNeeded()
                        let y = max(0, pane.textView.frame.height - pane.scrollView.contentView.bounds.height)
                        pane.scrollView.contentView.scroll(to: NSPoint(x: 0, y: y))
                        pane.scrollView.reflectScrolledClipView(pane.scrollView.contentView)
                    default: pane.textView.scrollToEndOfDocument(nil)
                    }
                }
            } else if env["NLOG_text"] == "plainview" {
                // A scroll view over a tall view that draws one color, with no text.
                let scroll = NSScrollView(frame: window.contentView!.bounds)
                scroll.hasVerticalScroller = true
                let tall = NSView(frame: NSRect(x: 0, y: 0, width: 1000, height: 40_000))
                tall.wantsLayer = true
                tall.layer?.backgroundColor = Theme.background.cgColor
                scroll.documentView = tall
                window.contentView!.addSubview(scroll)
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) {
                    scroll.contentView.scroll(to: NSPoint(x: 0, y: 39_000))
                    scroll.reflectScrolledClipView(scroll.contentView)
                }
            } else if let text = env["NLOG_text"], text.hasPrefix("lines") {
                let scroll = NSTextView.scrollableTextView()
                scroll.frame = window.contentView!.bounds
                let view = scroll.documentView as! NSTextView
                view.font = Theme.font("jetbrains", size: 13)
                view.string = (0..<2000).map { "plain line \($0) of the log, with some words after it" }.joined(separator: "\n")
                window.contentView!.addSubview(scroll)
                if text == "lines-end" { view.scrollToEndOfDocument(nil) }
            }
            DispatchQueue.main.asyncAfter(deadline: .now() + 3) { [self] in
                if let out = env["NLOG_OUT"] {
                    let data = try! JSONSerialization.data(withJSONObject: ["footprint_peak_mb": peakFootprintMB(), "footprint_end_mb": footprintMB(), "footprint_samples": samples], options: [.sortedKeys])
                    try! data.write(to: URL(fileURLWithPath: out))
                }
                NSApp.terminate(nil)
            }
        case "hold":
            open { [self] in
                try? Data("ready".utf8).write(to: URL(fileURLWithPath: env["NLOG_OUT"]! + ".ready"))
                DispatchQueue.main.asyncAfter(deadline: .now() + Double(env["NLOG_hold"] ?? "8")!) { [self] in finish() }
            }
        default:
            results["error"] = "unknown scenario"
            finish()
        }
    }

    var samples: [[Double]] = []

    func finish() {
        results["footprint_end_mb"] = footprintMB()
        results["footprint_peak_mb"] = peakFootprintMB()
        if !samples.isEmpty { results["footprint_samples"] = samples }
        results["revision_gaps"] = pane.revisionGaps
        results["core"] = [
            "tail_ms": pane.core.timings().tailMs, "history_ms": pane.core.timings().historyMs,
            "lines": pane.core.timings().lines, "changes_sent": pane.core.timings().changesSent,
            "lines_sent": pane.core.timings().linesSent, "listener_ms": pane.core.timings().listenerMs,
            "error": pane.core.timings().error ?? "",
        ] as [String: Any]
        if let out = env["NLOG_OUT"] {
            let data = try! JSONSerialization.data(withJSONObject: results, options: [.sortedKeys])
            try! data.write(to: URL(fileURLWithPath: out))
        }
        NSApp.terminate(nil)
    }

    func shot(_ name: String) {
        guard env["NLOG_noshot"] == nil, let dir = env["NLOG_SHOTS"], let view = window.contentView else { return }
        view.layoutSubtreeIfNeeded()
        view.displayIfNeeded()
        guard let rep = view.bitmapImageRepForCachingDisplay(in: view.bounds) else { return }
        view.cacheDisplay(in: view.bounds, to: rep)
        let url = URL(fileURLWithPath: dir).appendingPathComponent(name + ".png")
        try? rep.representation(using: .png, properties: [:])?.write(to: url)
    }

    /// Opens the core, waits for the first screen and the history, and in full storage puts the
    /// whole history in the view.
    func open(then next: @escaping () -> Void) {
        var firstDone = false
        var historyReady = false
        func proceed() {
            guard firstDone && historyReady else { return }
            results["footprint_first_and_core_history_mb"] = footprintMB()
            if storage == .full || storage == .once {
                let load = storage == .full ? pane.loadAllHistory : { [self] in pane.loadAllAtOnce(done: $1) }
                load(20_000) { [self] total, longest, chunks in
                    results["history_view_ms"] = total
                    results["history_longest_insert_ms"] = longest
                    results["history_chunks"] = chunks
                    results["lines_in_view"] = pane.shownLines
                    results["footprint_full_mb"] = footprintMB()
                    scrollChecks()
                    next()
                }
            } else {
                results["lines_in_view"] = pane.shownLines
                next()
            }
        }
        pane.onFirstScreen = { [self] in
            window.displayIfNeeded()
            results["first_screen_ms"] = msSinceStart()
            results["footprint_first_mb"] = footprintMB()
            results["lines_first_screen"] = pane.shownLines
            shot("first-\(scenario)-\(storage.rawValue)")
            firstDone = true
            proceed()
        }
        pane.onHistory = {
            historyReady = true
            proceed()
        }
        pane.start(socket: env["NLOG_SOCKET"]!, world: env["NLOG_WORLD"]!, coalesceMs: UInt32(env["NLOG_coalesce"] ?? "16") ?? 16)
    }

    /// Jumps to the top, the middle and the end, and times each jump to its drawn frame.
    func scrollChecks() {
        func timed(_ name: String, _ action: () -> Void) {
            let t0 = CFAbsoluteTimeGetCurrent()
            action()
            window.displayIfNeeded()
            results[name] = (CFAbsoluteTimeGetCurrent() - t0) * 1000
        }
        let length = pane.textStorage.length
        timed("jump_top_ms") { pane.textView.scrollToBeginningOfDocument(nil) }
        timed("jump_middle_ms") { pane.textView.scrollRangeToVisible(NSRange(location: length / 2, length: 0)) }
        timed("jump_end_ms") { pane.textView.scrollToEndOfDocument(nil) }
    }

    // MARK: Lines at a rate

    func rate() {
        let at = env["NLOG_at"] ?? "bottom"
        results["rate"] = Int(env["NLOG_rate"] ?? "0") ?? 0
        results["at"] = at
        if at == "back" {
            pane.textView.scrollRangeToVisible(NSRange(location: pane.textStorage.length / 2, length: 0))
            window.displayIfNeeded()
        }
        var mainMs: [Double] = []
        var latency: [Double] = []
        var received = 0
        var seenFeed = Set<Int>()
        var jumps = 0
        var ended = false
        let cpu0 = cpuSeconds()
        let wall0 = CFAbsoluteTimeGetCurrent()
        var edit: [Double] = [], layout: [Double] = [], draw: [Double] = [], commit: [Double] = []
        pane.onAppend = { [self] lines, ms, jumped, phases in
            mainMs.append(ms)
            if let phases {
                edit.append(phases.edit)
                layout.append(phases.layout)
                draw.append(phases.draw)
                commit.append(phases.commit)
            }
            if jumped { jumps += 1 }
            let now = nowMs()
            for line in lines {
                if line.text.hasPrefix("NLOG-END") {
                    guard !ended else { continue }
                    ended = true
                    DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) { [self] in
                        results["frames"] = meter.stop()
                        let wall = CFAbsoluteTimeGetCurrent() - wall0
                        results["cpu_share"] = (cpuSeconds() - cpu0) / wall
                        results["main_ms_per_change"] = summary(mainMs)
                        results["phases_ms"] = [
                            "edit": summary(edit), "layout": summary(layout),
                            "draw": summary(draw), "commit": summary(commit),
                        ]
                        results["phases_total_s"] = [
                            "edit": edit.reduce(0, +) / 1000, "layout": layout.reduce(0, +) / 1000,
                            "draw": draw.reduce(0, +) / 1000, "commit": commit.reduce(0, +) / 1000,
                            "wall": CFAbsoluteTimeGetCurrent() - wall0,
                        ]
                        results["latency_ms"] = summary(latency)
                        results["lines_received"] = received
                        let fed = Int(env["NLOG_fed"] ?? "0") ?? 0
                        let missing = (0..<fed).filter { !seenFeed.contains($0) }
                        results["missing_count"] = missing.count
                        results["missing_first"] = Array(missing.prefix(20))
                        results["jumps_while_back"] = jumps
                        results["still_back"] = !pane.atBottom
                        results["lines_in_view"] = pane.shownLines
                        shot("rate-\(storage.rawValue)-\(env["NLOG_rate"] ?? "")-\(at)")
                        finish()
                    }
                    continue
                }
                received += 1
                if let open = line.text.lastIndex(of: "("), let close = line.text[open...].firstIndex(of: ")"),
                   let n = Int(line.text[line.text.index(after: open)..<close]) {
                    seenFeed.insert(n)
                }
                if let range = line.text.range(of: "lat:"), let sent = Double(line.text[range.upperBound...]) {
                    latency.append(now - sent)
                }
            }
        }
        meter.start(on: pane.textView)
        try? Data("ready".utf8).write(to: URL(fileURLWithPath: env["NLOG_OUT"]! + ".ready"))
    }

    // MARK: Alignment

    /// The tagged lines of the tail.
    func tagged(_ keep: (String) -> Bool) -> [Line] {
        let snapshot = pane.core.snapshot()
        let newest = snapshot.panes.first?.newestLine ?? 0
        return pane.core.lines(pane: "main", before: newest + 1, n: 600).filter { keep($0.text) }
    }

    func align() {
        let rows = tagged { $0.hasSuffix(" | align") }
        let bars: [Int] = [0, 9, 24, 59]
        window.setContentSize(NSSize(width: 900, height: 1000))
        var configs: [[String: Any]] = []
        for fontName in ["jetbrains", "menlo", "sfmono"] {
            for snap in [false, true] {
                let styler = Styler(font: Theme.font(fontName, size: 13), snap: snap)
                pane.styler = styler
                pane.show(rows)
                let manager = pane.textView.textLayoutManager!
                manager.ensureLayout(for: manager.documentRange)
                window.displayIfNeeded()
                var rowResults: [[String: Any]] = []
                var misaligned = 0
                var worst = 0.0
                var offset = 0
                for row in rows {
                    let text = row.text as NSString
                    var xs: [CGFloat] = []
                    var search = NSRange(location: 0, length: text.length)
                    while true {
                        let found = text.range(of: "|", options: [], range: search)
                        if found.location == NSNotFound { break }
                        xs.append(x(at: offset + found.location, manager))
                        search = NSRange(location: found.location + 1, length: text.length - found.location - 1)
                    }
                    var deviations: [Double] = []
                    if xs.count == bars.count {
                        for (bar, x) in zip(bars, xs) {
                            deviations.append(Double(x - xs[0] - CGFloat(bar) * styler.cell))
                        }
                    }
                    let largest = deviations.map(abs).max() ?? .infinity
                    if largest > 1.0 { misaligned += 1 }
                    worst = max(worst, largest)
                    let probe = text.components(separatedBy: " | ")
                    rowResults.append([
                        "class": probe.count > 1 ? probe[1].trimmingCharacters(in: .whitespaces) : "",
                        "deviation_pt": deviations.map { ($0 * 100).rounded() / 100 },
                        "deviation_cells": (largest / Double(styler.cell) * 100).rounded() / 100,
                    ])
                    offset += text.length + 1
                }
                configs.append([
                    "font": fontName, "snap": snap, "cell_pt": Double(styler.cell),
                    "rows": rows.count, "misaligned_rows": misaligned,
                    "worst_pt": (worst * 100).rounded() / 100,
                    "worst_cells": (worst / Double(styler.cell) * 100).rounded() / 100,
                    "detail": rowResults,
                ])
                shot("align-\(fontName)-\(snap ? "snap" : "raw")")
            }
        }
        results["align"] = configs
        finish()
    }

    /// The x of the text at `offset`, from the text segments of TextKit 2.
    func x(at offset: Int, _ manager: NSTextLayoutManager) -> CGFloat {
        let start = manager.location(manager.documentRange.location, offsetBy: offset)!
        let end = manager.location(start, offsetBy: 1)!
        var x: CGFloat = .nan
        manager.enumerateTextSegments(in: NSTextRange(location: start, end: end)!, type: .standard, options: []) { _, frame, _, _ in
            x = frame.minX
            return false
        }
        return x
    }

    // MARK: A table of 120 columns in a narrow window

    func wide() {
        let table = tagged { $0.count == 120 && ($0.hasPrefix("+") || $0.hasPrefix("|")) }
        let before = tagged { $0.contains(" says, ") }.suffix(6)
        let lines = Array(before) + table
        window.setContentSize(NSSize(width: 600, height: 500))
        let base = Theme.font("jetbrains", size: 13)
        var modes: [String: Any] = [:]
        let tableNumbers = Set(table.map(\.number))
        func fragments() -> [Int] {
            // The number of rows that each table line takes.
            let manager = pane.textView.textLayoutManager!
            manager.ensureLayout(for: manager.documentRange)
            var counts: [Int] = []
            var index = 0
            manager.enumerateTextLayoutFragments(from: manager.documentRange.location, options: [.ensuresLayout]) { fragment in
                if index < lines.count && tableNumbers.contains(lines[index].number) {
                    // The last fragment also holds the empty line after the final line break.
                    counts.append(fragment.textLineFragments.filter { $0.characterRange.length > 0 }.count)
                }
                index += 1
                return true
            }
            return counts
        }
        let available = pane.textView.bounds.width - 2 * pane.textView.textContainerInset.width

        // Wrap: the text view's own line breaks.
        pane.styler = Styler(font: base, snap: true)
        pane.show(lines)
        window.displayIfNeeded()
        let wrapped = fragments()
        modes["wrap"] = ["rows_per_line": wrapped, "broken_lines": wrapped.filter { $0 > 1 }.count, "font_pt": 13]
        shot("wide-wrap")

        // Shrink: the whole pane takes a font size at which 120 columns fit.
        let cellPerPoint = Styler(font: base, snap: false).cell / 13
        let size = floor(available / (120 * cellPerPoint) * 10) / 10
        pane.styler = Styler(font: Theme.font("jetbrains", size: size), snap: true)
        pane.show(lines)
        window.displayIfNeeded()
        let shrunk = fragments()
        modes["shrink"] = ["rows_per_line": shrunk, "broken_lines": shrunk.filter { $0 > 1 }.count, "font_pt": size]
        shot("wide-shrink")

        // Shrink only the lines wider than the pane, and keep the rest at 13 points.
        pane.styler = Styler(font: base, snap: true)
        let mixed = pane.styler.attributed(lines)
        var location = 0
        for line in lines {
            let length = (line.text as NSString).length + 1
            if tableNumbers.contains(line.number) {
                mixed.addAttribute(.font, value: Theme.font("jetbrains", size: size), range: NSRange(location: location, length: length))
            }
            location += length
        }
        pane.textStorage.setAttributedString(mixed)
        window.displayIfNeeded()
        let lineShrunk = fragments()
        modes["shrink_wide_lines"] = ["rows_per_line": lineShrunk, "broken_lines": lineShrunk.filter { $0 > 1 }.count, "font_pt": size]
        shot("wide-shrink-lines")

        // Sideways scroll: no wrap, and a horizontal scroller.
        pane.styler = Styler(font: base, snap: true)
        pane.textView.isHorizontallyResizable = true
        pane.textView.autoresizingMask = []
        pane.textView.textContainer?.widthTracksTextView = false
        pane.textView.textContainer?.size = NSSize(width: CGFloat.greatestFiniteMagnitude, height: CGFloat.greatestFiniteMagnitude)
        pane.scrollView.hasHorizontalScroller = true
        pane.show(lines)
        pane.textView.sizeToFit()
        window.displayIfNeeded()
        let unwrapped = fragments()
        let t0 = CFAbsoluteTimeGetCurrent()
        let right = NSPoint(x: max(0, pane.textView.frame.width - pane.scrollView.contentView.bounds.width), y: pane.scrollView.contentView.bounds.minY)
        pane.scrollView.contentView.scroll(to: right)
        pane.scrollView.reflectScrolledClipView(pane.scrollView.contentView)
        window.displayIfNeeded()
        modes["scroll"] = [
            "rows_per_line": unwrapped, "broken_lines": unwrapped.filter { $0 > 1 }.count, "font_pt": 13,
            "document_width_pt": Double(pane.textView.frame.width),
            "visible_width_pt": Double(pane.scrollView.contentView.bounds.width),
            "scroll_right_ms": (CFAbsoluteTimeGetCurrent() - t0) * 1000,
        ]
        shot("wide-scroll-right")
        pane.scrollView.contentView.scroll(to: NSPoint(x: 0, y: right.y))
        pane.scrollView.reflectScrolledClipView(pane.scrollView.contentView)
        shot("wide-scroll-left")
        results["wide"] = modes
        results["available_pt"] = Double(available)
        finish()
    }

    // MARK: Colors

    func sgr() {
        let rows = tagged { $0.hasPrefix("sgr ") }
        let game = tagged { !$0.hasPrefix("sgr ") && !$0.hasSuffix(" | align") && $0.count < 110 }.suffix(12)
        window.setContentSize(NSSize(width: 1100, height: 520))
        pane.styler = Styler(font: Theme.font("jetbrains", size: 13), snap: true)
        pane.show(Array(game) + rows)
        window.displayIfNeeded()
        shot("sgr")
        var named: [[String: Any]] = []
        for (index, color) in Theme.ansi.enumerated() {
            named.append([
                "index": index, "name": Theme.ansiNames[index], "hex": Theme.ansiHex[index],
                "text_on_background": (Theme.contrast(color, Theme.background) * 100).rounded() / 100,
                "default_text_on_it": (Theme.contrast(Theme.foreground, color) * 100).rounded() / 100,
            ])
        }
        results["default_text_contrast"] = (Theme.contrast(Theme.foreground, Theme.background) * 100).rounded() / 100
        results["named"] = named
        results["rows"] = rows.count
        finish()
    }

    // MARK: Image lines

    /// Scrolls up past the image lines of the tail and back down, at one step for each frame, and
    /// copies a selection over an image line.
    func images() {
        let step = CGFloat(Double(env["NLOG_step"] ?? "40") ?? 40)
        let frames = Int(env["NLOG_frames"] ?? "600") ?? 600
        var imageLines = 0
        pane.textStorage.enumerateAttribute(.muImageURL, in: NSRange(location: 0, length: pane.textStorage.length)) { value, _, _ in
            if value != nil { imageLines += 1 }
        }
        results["image_lines_in_view"] = imageLines
        results["images_shown"] = ImageLine.enabled
        // Copy: a selection from two lines before an image line to two lines after it.
        let storage = pane.textStorage
        var urlRange: NSRange?
        storage.enumerateAttribute(.muImageURL, in: NSRange(location: 0, length: storage.length), options: .reverse) { value, range, stop in
            if value != nil { urlRange = range; stop.pointee = true }
        }
        let text = storage.string as NSString
        if let found = urlRange {
            var start = found.location
            for _ in 0..<3 { start = text.lineRange(for: NSRange(location: max(0, start - 1), length: 0)).location }
            var end = found.location + found.length
            for _ in 0..<2 { end = NSMaxRange(text.lineRange(for: NSRange(location: min(text.length - 1, end), length: 0))) }
            let selection = NSRange(location: start, length: end - start)
            pane.textView.setSelectedRange(selection)
            let board = NSPasteboard(name: NSPasteboard.Name("io.github.mu-portal.native-log-spike.copy"))
            board.clearContents()
            _ = pane.textView.writeSelection(to: board, types: [.string])
            let copied = board.string(forType: .string) ?? ""
            let url = storage.attribute(.muImageURL, at: found.location, effectiveRange: nil) as? String ?? ""
            results["copy"] = [
                "has_url": copied.contains(url), "has_object_char": copied.contains("\u{FFFC}"),
                "lines": copied.split(separator: "\n", omittingEmptySubsequences: false).count,
                "text": copied,
            ] as [String: Any]
            board.releaseGlobally()
            pane.textView.setSelectedRange(NSRange(location: storage.length, length: 0))
        } else if !ImageLine.enabled {
            results["copy"] = ["skipped": "images off"]
        }
        pane.textView.scrollToEndOfDocument(nil)
        window.displayIfNeeded()
        var halves: [[String: Any]] = []
        func run(direction: CGFloat, then: @escaping () -> Void) {
            let sweep = Sweeper(pane: pane, step: step, frames: frames / 2)
            sweep.direction = direction
            meter.start(on: pane.textView)
            sweep.done = { [self] in
                halves.append([
                    "direction": direction < 0 ? "up" : "down",
                    "frames": meter.stop(),
                    "content_jumps": sweep.jumps.count, "largest_jump_pt": sweep.jumps.map(abs).max() ?? 0,
                    "document_height_changes": sweep.heightChanges,
                    "scroller_backwards": sweep.knobBackwards,
                    "image_lines_passed": sweep.imageRowsSeen.count,
                ])
                then()
            }
            sweep.start()
        }
        run(direction: -1) { [self] in
            // At the top of the sweep, with image lines in view.
            if let found = urlRange {
                pane.textView.scrollRangeToVisible(found)
                window.displayIfNeeded()
            }
            shot("images-\(ImageLine.enabled ? "on" : "off")-top")
            run(direction: 1) { [self] in
                results["sweep"] = halves
                results["step_pt"] = Double(step)
                shot("images-\(ImageLine.enabled ? "on" : "off")")
                finish()
            }
        }
    }

    // MARK: Accessibility

    func a11y() {
        let view = pane.textView
        func timed<T>(_ name: String, _ body: () -> T) -> T {
            let t0 = CFAbsoluteTimeGetCurrent()
            let value = body()
            results[name] = (CFAbsoluteTimeGetCurrent() - t0) * 1000
            return value
        }
        results["role"] = view.accessibilityRole()?.rawValue ?? ""
        results["label"] = view.accessibilityLabel() ?? ""
        results["characters"] = timed("characters_ms") { view.accessibilityNumberOfCharacters() }
        let value = timed("value_ms") { view.accessibilityValue()?.count ?? -1 }
        results["value_length"] = value
        let visible = timed("visible_range_ms") { view.accessibilityVisibleCharacterRange() }
        results["visible_range"] = [visible.location, visible.length]
        let middle = visible.location + visible.length / 2
        let line = timed("line_for_index_ms") { view.accessibilityLine(for: middle) }
        let range = view.accessibilityRange(forLine: line)
        let spoken = timed("string_for_range_ms") { view.accessibilityString(for: range) ?? "" }
        let stored = (pane.textStorage.string as NSString).substring(with: range)
        results["row"] = [
            "line": line, "range": [range.location, range.length],
            "string": spoken, "same_as_text": spoken == stored,
            "has_escape": spoken.contains("\u{1b}"),
        ] as [String: Any]
        let frame = timed("frame_for_range_ms") { view.accessibilityFrame(for: range) }
        results["row_frame"] = [frame.minX, frame.minY, frame.width, frame.height]
        if let attributed = view.accessibilityAttributedString(for: range) {
            var keys = Set<String>()
            attributed.enumerateAttributes(in: NSRange(location: 0, length: attributed.length)) { attrs, _, _ in
                attrs.keys.forEach { keys.insert($0.rawValue) }
            }
            results["row_attribute_keys"] = keys.sorted()
        }
        finish()
    }
}
