import AppKit
import os

/// The signposts of the spike, for Instruments: subsystem `io.github.mu-portal.native-log-spike`,
/// category `frames`.
let signposter = OSSignposter(subsystem: "io.github.mu-portal.native-log-spike", category: "frames")

/// The CPU time of one append, in its phases, in ms.
struct Phases {
    var edit = 0.0     // the change of the text storage
    var layout = 0.0   // the layout of the viewport by TextKit 2 (CoreText line layout)
    var draw = 0.0     // the drawing of the dirty views (glyph rasterization into layers)
    var commit = 0.0   // the commit of the Core Animation transaction to the render server
}

/// Moves each change of the core to the main thread. The core calls it from its own threads.
final class Bridge: Listener, @unchecked Sendable {
    weak var log: LogPane?

    func onChange(change: Change) {
        DispatchQueue.main.async { [weak self] in
            self?.log?.handle(change)
        }
    }
}

/// How the text view holds the lines.
enum Storage: String {
    /// Every line of the pane, the whole history included, put in the view in chunks.
    case full
    /// Every line of the pane, put in the view in one step.
    case once
    /// A window of lines: the tail, and older pages as the view scrolls up.
    case window
}

/// The UTF-16 length that a line takes in the text storage, its line break included.
func storedLength(_ line: Line) -> Int {
    ImageLine.enabled && ImageLine.parse(line.text) != nil ? 2 : (line.text as NSString).length + 1
}

/// One pane: a TextKit 2 text view over the lines of the core.
final class LogPane: NSObject {
    let scrollView = NSScrollView()
    let textView: NSTextView
    let storage: Storage
    var styler: Styler
    private(set) var core: LogCore!
    let bridge = Bridge()

    /// The first page and the page of a scroll up.
    let page: UInt32 = UInt32(ProcessInfo.processInfo.environment["NLOG_page"] ?? "2000") ?? 2000
    /// The most lines that the window keeps while it follows the end.
    let windowMax = 20_000

    private(set) var newest: UInt64 = 0
    private(set) var oldest: UInt64 = 0
    private(set) var shownLines = 0
    private var lineLengths: [Int] = []  // window storage only: the UTF-16 length of each line
    private var lineNumbers: [UInt64] = []  // window storage only: the number of each line
    private var lastRevision: UInt64 = 0
    private(set) var revisionGaps = 0
    private var loadingOlder = false

    /// Calls of the scenario.
    var onFirstScreen: (() -> Void)?
    var onHistory: (() -> Void)?
    var onAppend: ((_ lines: [Line], _ mainMs: Double, _ jumped: Bool, _ phases: Phases?) -> Void)?
    /// Run each phase of an append at once and time it, instead of at the next frame.
    var timePhases = ProcessInfo.processInfo.environment["NLOG_phases"] != "0"

    init(storage: Storage, styler: Styler, frame: NSRect) {
        self.storage = storage
        self.styler = styler
        textView = LogTextView(usingTextLayoutManager: ProcessInfo.processInfo.environment["NLOG_tk1"] != "1")
        super.init()
        scrollView.frame = frame
        scrollView.autoresizingMask = [.width, .height]
        scrollView.hasVerticalScroller = true
        scrollView.drawsBackground = true
        scrollView.backgroundColor = Theme.background
        textView.frame = NSRect(origin: .zero, size: frame.size)
        textView.autoresizingMask = [.width]
        textView.isEditable = false
        textView.isSelectable = true
        textView.isRichText = true
        // A text view that draws its own background takes about 230 MB of graphics memory for
        // about a second at each jump to the end. The scroll view draws it instead.
        textView.drawsBackground = ProcessInfo.processInfo.environment["NLOG_tvbg"] == "1"
        textView.backgroundColor = Theme.background
        textView.textContainerInset = NSSize(width: 6, height: 6)
        textView.isVerticallyResizable = true
        textView.maxSize = NSSize(width: CGFloat.greatestFiniteMagnitude, height: CGFloat.greatestFiniteMagnitude)
        textView.textContainer?.widthTracksTextView = true
        textView.textContainer?.lineFragmentPadding = 0
        textView.font = styler.font
        textView.setAccessibilityLabel("Log of the world")
        if ProcessInfo.processInfo.environment["NLOG_plain"] == "1" {
            textView.writingToolsBehavior = .none
            textView.isAutomaticDataDetectionEnabled = false
            textView.isAutomaticLinkDetectionEnabled = false
            textView.isContinuousSpellCheckingEnabled = false
            textView.isGrammarCheckingEnabled = false
            textView.isAutomaticTextCompletionEnabled = false
        }
        scrollView.documentView = textView
        scrollView.contentView.postsBoundsChangedNotifications = true
        NotificationCenter.default.addObserver(
            self, selector: #selector(boundsChanged), name: NSView.boundsDidChangeNotification,
            object: scrollView.contentView)
        bridge.log = self
    }

    func start(socket: String, world: String, coalesceMs: UInt32) {
        core = LogCore(socket: socket, world: world, options: Options(tail: 5000, coalesceMs: coalesceMs), listener: bridge)
    }

    var textStorage: NSTextStorage { textView.textStorage! }

    /// True when the view shows the end of the text.
    var atBottom: Bool {
        let visible = scrollView.contentView.bounds
        return visible.maxY >= textView.frame.height - 4
    }

    /// The text offset of the first visible fragment.
    func topOffset() -> Int? {
        guard let manager = textView.textLayoutManager else { return nil }
        let point = NSPoint(x: 8, y: scrollView.contentView.bounds.minY + textView.textContainerInset.height + 1)
        guard let fragment = manager.textLayoutFragment(for: point) else { return nil }
        return manager.offset(from: manager.documentRange.location, to: fragment.rangeInElement.location)
    }

    func handle(_ change: Change) {
        switch change {
        case let .invalidated(revision, parts):
            lastRevision = revision
            for part in parts {
                switch part {
                case "pane:main": loadTail()
                case "history": onHistoryReady()
                default: break
                }
            }
        case let .linesAppended(revision, _, lines):
            if lastRevision != 0 && revision != lastRevision + 1 { revisionGaps += 1 }
            lastRevision = revision
            append(lines)
        }
    }

    private func loadTail() {
        guard scrollView.superview != nil else { return }
        let snapshot = core.snapshot()
        guard let pane = snapshot.panes.first else { return }
        let skip = UInt64(ProcessInfo.processInfo.environment["NLOG_skiptail"] ?? "0") ?? 0
        let lines = core.lines(pane: "main", before: pane.newestLine + 1 - skip, n: page)
        newest = lines.last?.number ?? 0
        oldest = lines.first?.number ?? 0
        let text = styler.attributed(lines)
        textStorage.setAttributedString(text)
        shownLines = lines.count
        lineLengths = lines.map(storedLength)
        lineNumbers = lines.map(\.number)
        textView.scrollToEndOfDocument(nil)
        onFirstScreen?()
    }

    private func onHistoryReady() {
        onHistory?()
    }

    /// Builds the text of every line off the main thread, and sets it in one step.
    func loadAllAtOnce(done: @escaping (_ totalMs: Double, _ longestMs: Double, _ chunks: Int) -> Void) {
        let started = CFAbsoluteTimeGetCurrent()
        DispatchQueue(label: "history").async { [self] in
            let snapshot = core.snapshot()
            let newestNow = snapshot.panes.first?.newestLine ?? 0
            var lines: [Line] = []
            var before = newestNow + 1
            while true {
                let page = core.lines(pane: "main", before: before, n: 50_000)
                guard let first = page.first else { break }
                lines.insert(contentsOf: page, at: 0)
                before = first.number
            }
            let built = Styler(font: styler.font, snap: styler.snap).attributed(lines)
            DispatchQueue.main.async { [self] in
                let t0 = CFAbsoluteTimeGetCurrent()
                // The spike drops lines that came while the text was built. No scenario feeds
                // lines at this time.
                textStorage.setAttributedString(built)
                shownLines = lines.count
                oldest = lines.first?.number ?? 0
                newest = max(newest, lines.last?.number ?? 0)
                textView.scrollToEndOfDocument(nil)
                let block = (CFAbsoluteTimeGetCurrent() - t0) * 1000
                done((CFAbsoluteTimeGetCurrent() - started) * 1000, block, 1)
            }
        }
    }

    /// Puts every older line in the view, in chunks, from the newest down. Returns the time of the
    /// longest chunk on the main thread, and the total, in ms, through `done`.
    func loadAllHistory(chunk: UInt32 = 20_000, done: @escaping (_ totalMs: Double, _ longestMs: Double, _ chunks: Int) -> Void) {
        let started = CFAbsoluteTimeGetCurrent()
        var longest = 0.0
        var chunks = 0
        let queue = DispatchQueue(label: "history")
        func next(before: UInt64) {
            queue.async { [self] in
                let lines = core.lines(pane: "main", before: before, n: chunk)
                if lines.isEmpty {
                    DispatchQueue.main.async {
                        done((CFAbsoluteTimeGetCurrent() - started) * 1000, longest, chunks)
                    }
                    return
                }
                // The text is built off the main thread, and only the insert runs on it.
                let built = Styler(font: styler.font, snap: styler.snap).attributed(lines)
                DispatchQueue.main.async { [self] in
                    let t0 = CFAbsoluteTimeGetCurrent()
                    let follow = atBottom
                    let anchorHeight = textView.frame.height
                    let anchorY = scrollView.contentView.bounds.minY
                    textStorage.insert(built, at: 0)
                    if follow {
                        textView.scrollToEndOfDocument(nil)
                    } else {
                        let delta = textView.frame.height - anchorHeight
                        scrollView.contentView.scroll(to: NSPoint(x: 0, y: anchorY + delta))
                    }
                    shownLines += lines.count
                    oldest = lines.first!.number
                    longest = max(longest, (CFAbsoluteTimeGetCurrent() - t0) * 1000)
                    chunks += 1
                    next(before: lines.first!.number)
                }
            }
        }
        next(before: oldest)
    }

    private func append(_ lines: [Line]) {
        guard !lines.isEmpty else { return }
        let t0 = CFAbsoluteTimeGetCurrent()
        let state = signposter.beginInterval("append", "\(lines.count) lines")
        let follow = atBottom
        let topBefore = follow ? nil : topOffset()
        let text = styler.attributed(lines)
        textStorage.append(text)
        newest = lines.last!.number
        shownLines += lines.count
        if storage == .window {
            lineLengths.append(contentsOf: lines.map(storedLength))
            lineNumbers.append(contentsOf: lines.map(\.number))
            if follow && lineLengths.count > windowMax + Int(page) {
                let drop = lineLengths.count - windowMax
                let length = lineLengths[0..<drop].reduce(0, +)
                lineLengths.removeFirst(drop)
                lineNumbers.removeFirst(drop)
                textStorage.deleteCharacters(in: NSRange(location: 0, length: length))
                shownLines -= drop
                oldest = lineNumbers.first ?? oldest
            }
        }
        if follow {
            textView.scrollToEndOfDocument(nil)
        }
        var phases: Phases?
        if timePhases {
            var p = Phases()
            let t1 = CFAbsoluteTimeGetCurrent()
            p.edit = (t1 - t0) * 1000
            signposter.emitEvent("edited")
            textView.textLayoutManager?.textViewportLayoutController.layoutViewport()
            let t2 = CFAbsoluteTimeGetCurrent()
            p.layout = (t2 - t1) * 1000
            signposter.emitEvent("laid out")
            textView.window?.displayIfNeeded()
            let t3 = CFAbsoluteTimeGetCurrent()
            p.draw = (t3 - t2) * 1000
            signposter.emitEvent("drawn")
            CATransaction.flush()
            p.commit = (CFAbsoluteTimeGetCurrent() - t3) * 1000
            phases = p
        }
        signposter.endInterval("append", state)
        let jumped = topBefore != nil && topOffset() != topBefore
        onAppend?(lines, (CFAbsoluteTimeGetCurrent() - t0) * 1000, jumped, phases)
    }

    /// In window storage, a scroll near the top asks the core for the page before it.
    @objc private func boundsChanged() {
        guard storage == .window, !loadingOlder, oldest > 1 else { return }
        let visible = scrollView.contentView.bounds
        guard visible.minY < visible.height * 2 else { return }
        loadingOlder = true
        let lines = core.lines(pane: "main", before: oldest, n: page)
        if let first = lines.first {
            let anchorHeight = textView.frame.height
            let anchorY = visible.minY
            textStorage.insert(styler.attributed(lines), at: 0)
            lineLengths.insert(contentsOf: lines.map(storedLength), at: 0)
            lineNumbers.insert(contentsOf: lines.map(\.number), at: 0)
            textView.layoutSubtreeIfNeeded()
            let delta = textView.frame.height - anchorHeight
            scrollView.contentView.scroll(to: NSPoint(x: 0, y: anchorY + delta))
            scrollView.reflectScrolledClipView(scrollView.contentView)
            oldest = first.number
            shownLines += lines.count
        }
        loadingOlder = false
    }

    /// Takes the content of `lines` as the whole text, for the scenarios that measure layout.
    func show(_ lines: [Line]) {
        textStorage.setAttributedString(styler.attributed(lines))
        shownLines = lines.count
    }
}
