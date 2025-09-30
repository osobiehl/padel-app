//! The components module contains all shared components for our tournament app. Components are the building blocks of dioxus apps.
//! They can be used to defined common UI elements like buttons, forms, and modals. In this app, we define player and court
//! management components for tournament planning.

mod hero;
pub use hero::{Player, PlayerManager};

mod echo;
pub use echo::{Court, CourtConfig, CourtManager, CourtType};

mod tournament;
pub use tournament::{Tournament, Match, PlayerStats, Team, Round};
