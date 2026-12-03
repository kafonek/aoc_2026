"""Custom timing-tree display for just run.

Mostly display code: collect completed spans and format their nested durations.
Also configure opt-in tracing; no collector or network exporter is used.
"""

import os
import sys
from contextlib import nullcontext


def disabled_span(_name: str):
    return nullcontext()


def configure_tracing():
    if os.environ.get("AOC_TRACE") != "1":
        return disabled_span

    from opentelemetry.sdk.trace import TracerProvider
    from opentelemetry.sdk.trace.export import (
        SimpleSpanProcessor,
        SpanExporter,
        SpanExportResult,
    )

    class TimingTree(SpanExporter):
        """Buffer child spans until their root closes, then print parent first."""

        def __init__(self):
            self.children = {}

        def export(self, spans):
            for span in spans:
                if span.parent is not None:
                    self.children.setdefault(span.parent.span_id, []).append(span)
                else:
                    lines = ["Timing (one run; parent includes children):"]
                    self.render(span, 0, lines)
                    print("\n".join(lines), file=sys.stderr)
            return SpanExportResult.SUCCESS

        def render(self, span, depth, lines):
            milliseconds = (span.end_time - span.start_time) / 1_000_000
            label = "  " * depth + span.name
            lines.append(f"  {label:<18} {milliseconds:>9.3f} ms")
            children = self.children.pop(span.context.span_id, [])
            for child in sorted(children, key=lambda child: child.start_time):
                self.render(child, depth + 1, lines)

    provider = TracerProvider()
    provider.add_span_processor(SimpleSpanProcessor(TimingTree()))
    return provider.get_tracer("aoc_2026").start_as_current_span
