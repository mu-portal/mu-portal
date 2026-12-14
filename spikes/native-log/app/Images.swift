import AppKit

extension NSAttributedString.Key {
    /// The URL of an image line, on its attachment character.
    static let muImageURL = NSAttributedString.Key("muImageURL")
}

/// Image lines of the spike: `image:<rows>x<columns> <url>`. The app draws a local test image for
/// each URL and never fetches it.
enum ImageLine {
    static let enabled = ProcessInfo.processInfo.environment["NLOG_images"] != "0"
    nonisolated(unsafe) static var cache: [String: NSImage] = [:]

    static func parse(_ text: String) -> (rows: Int, columns: Int, url: String)? {
        guard text.hasPrefix("image:") else { return nil }
        let rest = text.dropFirst(6)
        guard let space = rest.firstIndex(of: " ") else { return nil }
        let size = rest[..<space].split(separator: "x").compactMap { Int($0) }
        guard size.count == 2 else { return nil }
        return (min(max(size[0], 1), 297), min(max(size[1], 1), 297), String(rest[rest.index(after: space)...]))
    }

    /// A test image: a gradient with the last part of the URL on it.
    static func image(for url: String, size: NSSize) -> NSImage {
        if let known = cache[url] { return known }
        let image = NSImage(size: size, flipped: false) { rect in
            let hue = CGFloat(abs(url.hashValue % 360)) / 360
            NSGradient(starting: NSColor(hue: hue, saturation: 0.5, brightness: 0.5, alpha: 1),
                       ending: NSColor(hue: hue, saturation: 0.6, brightness: 0.25, alpha: 1))!.draw(in: rect, angle: 30)
            (url.split(separator: "/").last.map(String.init) ?? url).draw(
                at: NSPoint(x: 6, y: 4), withAttributes: [.foregroundColor: NSColor.white, .font: NSFont.systemFont(ofSize: 11)])
            return true
        }
        cache[url] = image
        return image
    }

    /// The attachment of an image line: `rows` lines high and `columns` cells wide.
    static func attachment(rows: Int, columns: Int, url: String, cell: CGFloat, lineHeight: CGFloat) -> NSAttributedString {
        let size = NSSize(width: CGFloat(columns) * cell, height: CGFloat(rows) * lineHeight)
        let attachment = NSTextAttachment()
        attachment.image = image(for: url, size: size)
        attachment.bounds = NSRect(origin: .zero, size: size)
        let text = NSMutableAttributedString(attachment: attachment)
        text.addAttribute(.muImageURL, value: url, range: NSRange(location: 0, length: text.length))
        return text
    }
}

/// The text view of the log. Its copy text gives the URL of each image line, as the terminal
/// client does.
final class LogTextView: NSTextView {
    static let copyURL = ProcessInfo.processInfo.environment["NLOG_copyurl"] != "0"

    override func writeSelection(to pboard: NSPasteboard, type: NSPasteboard.PasteboardType) -> Bool {
        guard LogTextView.copyURL, type == .string, let storage = textStorage else {
            return super.writeSelection(to: pboard, type: type)
        }
        var text = ""
        for value in selectedRanges {
            let range = value.rangeValue
            storage.enumerateAttribute(.muImageURL, in: range) { url, part, _ in
                if let url = url as? String {
                    text += url
                } else {
                    text += (storage.string as NSString).substring(with: part)
                }
            }
        }
        pboard.declareTypes([.string], owner: nil)
        return pboard.setString(text, forType: .string)
    }

    override func writeSelection(to pboard: NSPasteboard, types: [NSPasteboard.PasteboardType]) -> Bool {
        guard LogTextView.copyURL else { return super.writeSelection(to: pboard, types: types) }
        return writeSelection(to: pboard, type: .string)
    }
}
