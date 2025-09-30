use crate::components::{CourtConfig, CourtManager, Player, PlayerManager};
use crate::{Route, TournamentConfig, MatchmakingAlgorithmType};
use dioxus::prelude::*;

/// The Home page component that will be rendered when the current route is `[Route::Home]`
#[component]
pub fn Home() -> Element {
    // Use global context instead of local signals
    let players: Signal<Vec<Player>> = use_context();
    let court_config: Signal<CourtConfig> = use_context();
    let mut tournament_config: Signal<TournamentConfig> = use_context();

    // Reset tournament ended state when arriving at home page
    use_effect(move || {
        tournament_config.with_mut(|config| {
            config.is_ended = false;
        });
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

                div {
                    class: "configuration-section",
                    TournamentSettings { tournament_config }
                }

                if !players.read().is_empty() && court_config.read().total_courts() > 0 {
                    div {
                        class: "tournament-actions",
                        Link {
                            to: Route::Tournament { id: 1 },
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

#[component]
fn TournamentSettings(tournament_config: Signal<TournamentConfig>) -> Element {
    rsx! {
        div {
            class: "tournament-settings",
            h2 { "Tournament Settings" }

            div {
                class: "setting-item",
                label {
                    "Points per Round: "
                    input {
                        r#type: "number",
                        min: "1",
                        max: "50",
                        value: "{tournament_config.read().points_per_round}",
                        oninput: move |event| {
                            if let Ok(value) = event.value().parse::<i32>() {
                                tournament_config.with_mut(|config| {
                                    config.points_per_round = value;
                                });
                            }
                        }
                    }
                }
                p {
                    class: "setting-description",
                    "Total points that should be scored in each match (default: 21)"
                }
            }

            div {
                class: "setting-item",
                label {
                    "Matchmaking Algorithm: "
                    select {
                        value: match tournament_config.read().matchmaking_algorithm {
                            MatchmakingAlgorithmType::Americano => "americano",
                            MatchmakingAlgorithmType::Mexicano => "mexicano",
                        },
                        onchange: move |event| {
                            let algorithm = match event.value().as_str() {
                                "mexicano" => MatchmakingAlgorithmType::Mexicano,
                                _ => MatchmakingAlgorithmType::Americano,
                            };
                            tournament_config.with_mut(|config| {
                                config.matchmaking_algorithm = algorithm;
                            });
                        },
                        option { value: "americano", "Americano" }
                        option { value: "mexicano", "Mexicano" }
                    }
                }
                p {
                    class: "setting-description",
                    match tournament_config.read().matchmaking_algorithm {
                        MatchmakingAlgorithmType::Americano => "Focuses on partnership variety and randomization",
                        MatchmakingAlgorithmType::Mexicano => "Prioritizes equal games and skill-based matchups",
                    }
                }
            }
        }
    }
}
