//! Render completed spans as one small timing tree for this synchronous runner.

use std::time::Instant;
use tracing::{Id, Subscriber, span::Attributes};
use tracing_subscriber::{Layer, layer::Context, registry::LookupSpan};

struct Timing {
    started: Instant,
    children: Vec<Row>,
}

struct Row {
    name: &'static str,
    milliseconds: f64,
    children: Vec<Row>,
}

impl Row {
    fn render(&self, depth: usize, output: &mut String) {
        use std::fmt::Write;
        let label = format!("{}{}", "  ".repeat(depth), self.name);
        // Formatting into a String cannot fail.
        writeln!(output, "  {label:<18} {:>9.3} ms", self.milliseconds).unwrap();
        for child in &self.children {
            child.render(depth + 1, output);
        }
    }
}

pub struct TimingTree;

impl<S> Layer<S> for TimingTree
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_new_span(&self, _attributes: &Attributes<'_>, id: &Id, context: Context<'_, S>) {
        if let Some(span) = context.span(id) {
            span.extensions_mut().insert(Timing {
                started: Instant::now(),
                children: Vec::new(),
            });
        }
    }

    fn on_close(&self, id: Id, context: Context<'_, S>) {
        let Some(span) = context.span(&id) else {
            return;
        };
        let Some(timing) = span.extensions_mut().remove::<Timing>() else {
            return;
        };
        let row = Row {
            name: span.name(),
            milliseconds: timing.started.elapsed().as_secs_f64() * 1000.0,
            children: timing.children,
        };
        if let Some(parent) = span.parent() {
            if let Some(timing) = parent.extensions_mut().get_mut::<Timing>() {
                timing.children.push(row);
            }
        } else {
            let mut output = String::from("Timing (one run; parent includes children):\n");
            row.render(0, &mut output);
            eprint!("{output}");
        }
    }
}
