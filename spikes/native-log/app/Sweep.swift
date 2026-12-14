import AppKit
import QuartzCore

/// Scrolls the pane by a fixed step at each frame, and checks at each step that the text moved by
/// the step: no jump of the content and no jump of the scroll bar.
final class Sweeper: NSObject {
    let pane: LogPane
    let step: CGFloat
    var remaining: Int
    var direction: CGFloat = -1
    var done: (() -> Void)?
    private var link: CADisplayLink?
    private(set) var jumps: [Double] = []
    private(set) var heightChanges = 0
    private(set) var knobBackwards = 0
    private(set) var imageRowsSeen = Set<Int>()
    private var lastKnob: Double?

    init(pane: LogPane, step: CGFloat, frames: Int) {
        self.pane = pane
        self.step = step
        remaining = frames
    }

    func start() {
        link = pane.textView.displayLink(target: self, selector: #selector(tick(_:)))
        link?.add(to: .main, forMode: .common)
    }

    /// The top fragment and its distance from the top of the visible area.
    private func anchor() -> (offset: Int, y: CGFloat)? {
        guard let manager = pane.textView.textLayoutManager else { return nil }
        let clip = pane.scrollView.contentView.bounds
        let point = NSPoint(x: 8, y: clip.minY + pane.textView.textContainerInset.height + 1)
        guard let fragment = manager.textLayoutFragment(for: point) else { return nil }
        let offset = manager.offset(from: manager.documentRange.location, to: fragment.rangeInElement.location)
        return (offset, fragment.layoutFragmentFrame.minY + pane.textView.textContainerInset.height - clip.minY)
    }

    @objc private func tick(_ link: CADisplayLink) {
        guard remaining > 0 else {
            link.invalidate()
            done?()
            return
        }
        remaining -= 1
        let before = anchor()
        let height = pane.textView.frame.height
        let clip = pane.scrollView.contentView.bounds
        let y = min(max(0, clip.minY + direction * step), pane.textView.frame.height - clip.height)
        pane.scrollView.contentView.scroll(to: NSPoint(x: 0, y: y))
        pane.scrollView.reflectScrolledClipView(pane.scrollView.contentView)
        pane.textView.textLayoutManager?.textViewportLayoutController.layoutViewport()
        let moved = y - clip.minY
        if pane.textView.frame.height != height { heightChanges += 1 }
        if let before, let after = anchor(), after.offset == before.offset {
            // The same fragment must sit `moved` points higher.
            let error = Double(after.y - (before.y - moved))
            if abs(error) > 1 { jumps.append(error) }
        }
        let knob = pane.scrollView.verticalScroller?.doubleValue ?? 0
        if let lastKnob, (direction < 0 && knob > lastKnob + 1e-6) || (direction > 0 && knob < lastKnob - 1e-6) {
            knobBackwards += 1
        }
        lastKnob = knob
        if let manager = pane.textView.textLayoutManager, let viewport = manager.textViewportLayoutController.viewportRange {
            pane.textStorage.enumerateAttribute(
                .muImageURL, in: NSRange(manager.offset(from: manager.documentRange.location, to: viewport.location)..<manager.offset(from: manager.documentRange.location, to: viewport.endLocation))
            ) { value, range, _ in
                if value != nil { imageRowsSeen.insert(range.location) }
            }
        }
    }
}
