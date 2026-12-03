//! Custom timing-tree display for just run.
//!
//! Mostly display code: collect completed spans and format their nested durations.
//! Also configure opt-in tracing and provide span guards for the shared runner.

use ::tracing::{Id, Subscriber, span::Attributes};
use std::{env, error::Error, time::Instant};
use tracing_subscriber::prelude::*;
use tracing_subscriber::{Layer, layer::Context, registry::LookupSpan};

/// Keeps span creation disabled entirely during benchmark runs.
pub struct Tracing {
    enabled: bool,
}

pub fn configure() -> Result<Tracing, Box<dyn Error>> {
    let enabled = env::var("AOC_TRACE").as_deref() == Ok("1");
    if enabled {
        tracing_subscriber::registry().with(TimingTree).try_init()?;
    }
    Ok(Tracing { enabled })
}

impl Tracing {
    /// The returned guard closes the span when its block ends.
    pub fn span(&self, name: &str) -> Option<::tracing::span::EnteredSpan> {
        if !self.enabled {
            return None;
        }
        // tracing requires static callsites; keep its macros out of the pipeline.
        let span = match name {
            "run" => ::tracing::info_span!("run"),
            "read" => ::tracing::info_span!("read"),
            "parse" => ::tracing::info_span!("parse"),
            "solve" => ::tracing::info_span!("solve"),
            "part1" => ::tracing::info_span!("part1"),
            "part2" => ::tracing::info_span!("part2"),
            _ => panic!("unknown pipeline span: {name}"),
        };
        Some(span.entered())
    }
}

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
