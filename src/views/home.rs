use crate::components::{CourtConfig, CourtManager, Player, PlayerManager};
use dioxus::prelude::*;

/// The Home page component that will be rendered when the current route is `[Route::Home]`
#[component]
pub fn Home() -> Element {
    let players = use_signal(|| Vec::<Player>::new());
    let court_config = use_signal(|| CourtConfig {
        single_courts: 2,
        double_courts: 1,
    });

    rsx! {
        div {
            class: "tournament-planner",

            header {
                class: "app-header",
                h1 { "Americano Tournament Planner" }
                p { "Configure your tournament by adding players and setting up courts" }
            }

            main {
                class: "main-content",

                div {
                    class: "configuration-section",
                    PlayerManager { players }
                }

                div {
                    class: "configuration-section",
                    CourtManager { court_config }
                }

                if !players.read().is_empty() && court_config.read().total_courts() > 0 {
                    div {
                        class: "tournament-actions",
                        button {
                            class: "start-tournament-btn",
                            "Start Tournament"
                        }

                        div {
                            class: "tournament-info",
                            p { "Ready to start with {players.read().len()} players on {court_config.read().total_courts()} courts" }
                        }
                    }
                }
            }
        }
    }
}
