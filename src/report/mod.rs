//! Decision-oriented report presentation models and renderers.

mod github;
mod model;
mod render;

pub use github::AnnotationOptions;
pub use model::{
    Badge, Confidence, DetailLevel, Finding, FindingGroup, Metric, NextStep, RenderOptions, Report,
    ReportLabels, ScopeNote, Trend, Vocabulary,
};
