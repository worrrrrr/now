//! Astrological chart engines. Pure computation; no database or UI.

mod aspects;
mod bazi;
pub mod detect;
mod engine;
mod error;
mod forecast;
mod hd_tables;
mod human_design;
mod pluto;
mod time;
mod types;
mod vedic;
mod western;

pub use aspects::{Aspect, AspectKind, detect_aspect};
pub use bazi::{
    BRANCHES, BaziChart, BranchInteraction, LuckPillar, STEMS, annual_pillar, compute_bazi,
    compute_bazi_with_gender, compute_bazi_with_options, compute_from, compute_from_with_gender,
};
pub use engine::{ChartEngine, ENGINE, compute};
pub use error::AstroError;
pub use forecast::{
    CompositeChart, Synastry, SynastryAspect, TransitReport, composite, progressed, solar_return,
    synastry, transits,
};
pub use human_design::{
    Activation, GatePosition, HumanDesignChart, compute_human_design, degree_to_gate,
};
pub use time::{ResolvedTime, resolve_time};
pub use types::{
    Angles, BirthData, BodyPosition, Chart, ChartMeta, ChartRequest, Cusp, NakshatraInfo, Track,
};
pub use vedic::{GocharaPosition, gochara};
