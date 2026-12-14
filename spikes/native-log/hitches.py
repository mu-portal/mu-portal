"""Summarizes an Instruments trace of the template "Animation Hitches" as one JSON object.

Usage: hitches.py <trace> <process name>

For each frame of the display that shows the process, the trace holds the time of the update in
the app (the commit), of the render preparation in the render server, and of the GPU.
"""

import json
import statistics
import subprocess
import sys
import xml.etree.ElementTree as ET

TABLES = ["hitches", "hitches-updates", "hitches-renders", "hitches-gpu", "hitches-frame-lifetimes"]


def rows(trace, schema):
    xpath = f'/trace-toc/run[@number="1"]/data/table[@schema="{schema}"]'
    xml = subprocess.check_output(["xcrun", "xctrace", "export", "--input", trace, "--xpath", xpath])
    root = ET.fromstring(xml)
    names = [col.findtext("mnemonic") for col in root.iter("col")]
    seen = {}
    out = []
    for row in root.iter("row"):
        values = []
        for cell in row:
            if "ref" in cell.attrib:
                cell = seen[cell.attrib["ref"]]
            elif "id" in cell.attrib:
                seen[cell.attrib["id"]] = cell
            for inner in cell.iter():
                if "id" in inner.attrib:
                    seen.setdefault(inner.attrib["id"], inner)
            values.append(cell)
        out.append(dict(zip(names, values)))
    return out


def ms(cell):
    return int(cell.text) / 1e6


def spread(values):
    if not values:
        return {"count": 0}
    values = sorted(values)
    return {
        "count": len(values),
        "p50_ms": round(statistics.median(values), 3),
        "p95_ms": round(values[min(len(values) - 1, int(len(values) * 0.95))], 3),
        "max_ms": round(values[-1], 3),
        "sum_ms": round(sum(values), 1),
    }


def main():
    trace, process = sys.argv[1:3]
    updates = rows(trace, "hitches-updates")
    mine = [r for r in updates if r["process"].attrib.get("fmt", "").startswith(process)]
    displays = sorted({r["display"].text for r in mine})
    on_display = lambda r: r["display"].text in displays
    renders = [r for r in rows(trace, "hitches-renders") if on_display(r)]
    gpu = [r for r in rows(trace, "hitches-gpu") if on_display(r)]
    frames = [r for r in rows(trace, "hitches-frame-lifetimes") if on_display(r)]
    hitches = rows(trace, "hitches")
    span_ms = max(ms(r["start"]) + ms(r["duration"]) for r in gpu) - min(ms(r["start"]) for r in gpu)
    result = {
        "process": process,
        "displays": displays,
        "span_ms": round(span_ms, 1),
        "app_update": spread([ms(r["duration"]) for r in mine]),
        "other_updates": spread(
            [ms(r["duration"]) for r in updates if r not in mine and on_display(r)]
        ),
        "render_prepare": spread([ms(r["duration"]) for r in renders]),
        "offscreen_passes": sum(int(r["offscreen-passes"].text) for r in renders),
        "gpu": spread([ms(r["duration"]) for r in gpu]),
        "frame_lifetime": spread([ms(r["duration"]) for r in frames]),
        "hitches": {
            "count": len(hitches),
            "of_process": sum(
                1 for r in hitches if r["process"].attrib.get("fmt", "").startswith(process)
            ),
            "duration": spread([ms(r["duration"]) for r in hitches]),
            "issues": sorted({(r["narrative-description"].attrib.get("fmt") or "") for r in hitches}),
        },
    }
    result["gpu_share_of_span"] = round(result["gpu"]["sum_ms"] / span_ms, 4)
    print(json.dumps(result, sort_keys=True))


main()
