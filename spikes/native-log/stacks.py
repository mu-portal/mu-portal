#!/usr/bin/env python3
"""Sorts the main-thread samples of a `sample` report into the phases of a frame.

Usage: stacks.py <sample report>

Each sample of the main thread goes to the first phase whose rule matches its stack:
- idle: the run loop waits for an event
- draw: glyphs and shapes rasterized on the CPU (Core Graphics, the draw of CoreText), also
  inside a Core Animation commit
- layout: line layout of TextKit 2 and CoreText, also inside a Core Animation commit
- commit: the rest of a Core Animation commit (layer tree, encode, send to the render server)
- edit: the text storage and the attributed strings
- core: the Rust core and the binding
- other: the rest
It prints one JSON object: the share of each phase in the busy samples, and the counts.
"""
import json
import re
import sys

LINE = re.compile(r"^(?P<indent>[ +|!:]*)(?P<count>\d+) (?P<frame>.*)$")

RULES = [
    ("draw", re.compile(r"CABackingStoreUpdate|CGDisplayList|dlRecorder|CGContextDelegateDrawGlyphs|"
                        r"CGContextDraw|CTFontDrawGlyphs|CTLineDraw|CTRunDraw|ripc_|RIPLayer|"
                        r"ripd_|draw_glyphs|CGGlyphLockAccess|glyph_bitmap|CGFontRenderGlyph|"
                        r"drawRect|drawLayer|_drawRect|NSTextLayoutFragment draw|"
                        r"CA::Layer::display|backing_callback|-\[NSView _drawRect")),
    ("layout", re.compile(r"NSTextLayoutManager|NSTextLayoutFragment|NSTextViewportLayoutController|"
                          r"NSTextLineFragment|CTTypesetter|CTLine|TLine|TTypesetter|TRun|"
                          r"CTFramesetter|layoutFragment|ensureLayout|"
                          r"\(in UIFoundation\)|\(in CoreText\)|\(in libFontParser\.dylib\)")),
    ("commit", re.compile(r"CA::Transaction::commit|CA::Context::commit_transaction|"
                          r"CATransaction flush|CA::Transaction::flush")),
    ("edit", re.compile(r"NSTextStorage|NSAttributedString|NSConcreteMutableAttributedString|"
                        r"Styler|attributed|replaceCharacters|processEditing")),
    ("core", re.compile(r"native_log|uniffi|LogCore|Bridge")),
]
IDLE = re.compile(r"mach_msg|__CFRunLoopServiceMachPort|kevent|__psynch_cvwait")


def main_thread(lines):
    out = []
    inside = False
    for line in lines:
        if "com.apple.main-thread" in line:
            inside = True
            continue
        if inside:
            if re.match(r"^\s{4}\d+ Thread_", line) or not line.strip():
                break
            out.append(line.rstrip("\n"))
    return out


def classify(path):
    leaf = path[-1]
    if IDLE.search(leaf) and any("CFRunLoopRun" in frame for frame in path):
        return "idle"
    joined = "\n".join(path)
    for name, rule in RULES:
        if rule.search(joined):
            return name
    return "other"


def main():
    lines = main_thread(open(sys.argv[1], encoding="utf-8", errors="replace"))
    nodes = []
    for line in lines:
        match = LINE.match(line)
        if match:
            nodes.append((len(match.group("indent")), int(match.group("count")), match.group("frame")))
    counts = {}
    stack = []
    for i, (depth, count, frame) in enumerate(nodes):
        while stack and stack[-1][0] >= depth:
            stack.pop()
        stack.append((depth, frame))
        # The self count is the count less the counts of the direct children.
        direct = []
        for later_depth, later_count, _ in nodes[i + 1:]:
            if later_depth <= depth:
                break
            if not direct or later_depth == direct[0][0]:
                direct.append((later_depth, later_count))
        children = sum(c for _, c in direct)
        own = count - children
        if own > 0:
            phase = classify([f for _, f in stack])
            counts[phase] = counts.get(phase, 0) + own
    total = sum(counts.values())
    busy = total - counts.get("idle", 0)
    print(json.dumps({
        "samples": total,
        "busy_share_of_time": round(busy / total, 3) if total else 0,
        "share_of_busy": {k: round(v / busy, 3) for k, v in sorted(counts.items()) if k != "idle"} if busy else {},
        "counts": counts,
    }, sort_keys=True))


if __name__ == "__main__":
    main()
