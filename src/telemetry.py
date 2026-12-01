"""Opt-in local OpenTelemetry output; no collector or network exporter."""

import os
import sys

from opentelemetry import trace


tracer = trace.get_tracer("aoc_2026")


def configure_tracing() -> None:
    if os.environ.get("AOC_TRACE") != "1":
        return

    # Import and initialize the recording SDK only when tracing is requested.
    from opentelemetry.sdk.trace import TracerProvider
    from opentelemetry.sdk.trace.export import ConsoleSpanExporter, SimpleSpanProcessor

    def format_span(span) -> str:
        milliseconds = (span.end_time - span.start_time) / 1_000_000
        return f"{span.name}: {milliseconds:.3f} ms {dict(span.attributes)}\n"

    provider = TracerProvider()
    exporter = ConsoleSpanExporter(out=sys.stderr, formatter=format_span)
    provider.add_span_processor(SimpleSpanProcessor(exporter))
    trace.set_tracer_provider(provider)
