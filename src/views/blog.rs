use crate::Route;
use crate::components::{Tournament as TournamentStruct, Player, CourtConfig};
use crate::TournamentConfig;
use dioxus::prelude::*;

const TOURNAMENT_CSS: Asset = asset!("/assets/styling/tournament.css");

/// The Tournament page component that will be rendered when the current route is `[Route::Tournament]`
///
/// The component takes an `id` prop of type `i32` from the route enum representing the tournament ID.
#[component]
pub fn Tournament(id: i32) -> Element {
    // Get tournament configuration from global context
    let players: Signal<Vec<Player>> = use_context();
    let court_config: Signal<CourtConfig> = use_context();
    let mut tournament_config: Signal<TournamentConfig> = use_context();

    // Create tournament using real data from context
    let mut tournament = use_signal(|| {
        let player_list = players.read().clone();
        let court_conf = court_config.read().clone();

        // Only create tournament if we have sufficient players and courts
        if player_list.len() >= 4 && court_conf.total_courts() > 0 {
            TournamentStruct::new(id, player_list, court_conf)
        } else {
            // Create empty tournament structure for display
            TournamentStruct::new(id, Vec::new(), CourtConfig { single_courts: 0, double_courts: 0 })
        }
    });

    // Store pending scores for incomplete matches
    let mut pending_scores = use_signal(|| std::collections::HashMap::<usize, (i32, i32)>::new());

    // Track which round we're currently viewing (for navigation)
    let mut viewing_round = use_signal(|| tournament.read().current_round);

    // Check if tournament is ended
    let is_tournament_ended = tournament_config.read().is_ended;

    let handle_continue = move |_| {
        tournament.with_mut(|t| {
            if let Some(current_round) = t.rounds.get_mut(t.current_round) {
                let scores = pending_scores.read();
                for match_ref in current_round.matches.iter_mut() {
                    if !match_ref.is_completed {
                        if let Some(&(team1_score, team2_score)) = scores.get(&match_ref.id) {
                            match_ref.update_scores(team1_score, team2_score);
                        }
                    }
                }
            }
        });
        // Clear pending scores after submission
        pending_scores.set(std::collections::HashMap::new());
    };

    let handle_advance_round = move |_| {
        tournament.with_mut(|t| {
            t.complete_round();
        });
        // Update viewing round to the new current round
        viewing_round.set(tournament.read().current_round);
    };

    let handle_end_tournament = move |_| {
        tournament_config.with_mut(|config| {
            config.is_ended = true;
        });
    };

    let mut handle_navigate_round = move |round_index: usize| {
        viewing_round.set(round_index);
    };

    let current_round = tournament.read().current_round;
    let viewing_round_index = *viewing_round.read();
    let round_data = tournament.read().get_round(viewing_round_index).cloned();
    let points_per_round = tournament_config.read().points_per_round;

    rsx! {
        document::Link { rel: "stylesheet", href: TOURNAMENT_CSS }

        div {
            class: "tournament-page",

            header {
                class: "tournament-header",
                h1 { "Tournament #{id}" }
                p { "Manage your americano tournament matches and rounds" }
            }

            main {
                class: "tournament-content",

                div {
                    class: "tournament-status",

                    // Check if tournament is ended
                    if is_tournament_ended {
                        div {
                            class: "tournament-ended",
                            h2 { "🏆 Tournament Ended" }
                            p { "The tournament has been completed." }
                        }
                    } else if players.read().len() < 4 || court_config.read().total_courts() == 0 {
                        // Check if tournament is properly configured
                        div {
                            class: "tournament-error",
                            h2 { "Tournament Configuration Required" }
                            if players.read().len() < 4 {
                                p { "⚠️ Minimum 4 players required. Current: {players.read().len()}" }
                            }
                            if court_config.read().total_courts() == 0 {
                                p { "⚠️ At least 1 court required." }
                            }
                            Link {
                                to: Route::Home {},
                                class: "config-link",
                                "← Go back to configure players and courts"
                            }
                        }
                    } else {
                        div {
                            class: "round-navigation",
                            h2 {
                                "Round {viewing_round_index + 1}"
                                if viewing_round_index != current_round {
                                    span { class: "viewing-past", " (Viewing Past Round)" }
                                }
                            }

                            // Round navigation buttons
                            if tournament.read().rounds.len() > 1 {
                                div {
                                    class: "round-nav-buttons",
                                    for (round_index, _round) in tournament.read().rounds.iter().enumerate() {
                                        button {
                                            class: if round_index == viewing_round_index { "round-btn active" } else { "round-btn" },
                                            onclick: move |_| handle_navigate_round(round_index),
                                            "R{round_index + 1}"
                                        }
                                    }
                                }
                            }

                            if let Some(round) = &round_data {
                                if round.is_completed() {
                                    p { class: "status-completed", "✓ Round completed" }
                                } else {
                                    p { class: "status-in-progress", "Round in progress..." }
                                }
                            }

                            // End tournament button
                            div {
                                class: "end-tournament-section",
                                button {
                                    class: "end-tournament-btn",
                                    onclick: handle_end_tournament,
                                    "End Tournament"
                                }
                            }
                        }
                    }
                }

                // Only show matches if tournament is properly configured
                if players.read().len() >= 4 && court_config.read().total_courts() > 0 {
                    if let Some(round) = round_data {
                        div {
                            class: "matches-container",
                            h3 { "Matches" }

                            for match_data in round.matches.iter() {
                                MatchCard {
                                    key: "{match_data.id}",
                                    match_data: match_data.clone(),
                                    pending_scores: pending_scores,
                                    points_per_round: points_per_round,
                                    is_viewing_past: viewing_round_index != current_round
                                }
                            }
                        }

                        // Continue button for score submission (only show for current round)
                        if !round.is_completed() && viewing_round_index == current_round && !is_tournament_ended {
                            div {
                                class: "continue-button",
                                button {
                                    class: "continue-btn",
                                    onclick: handle_continue,
                                    "Submit All Scores"
                                }
                            }
                        }

                        div {
                            class: "tournament-actions",
                            if round.is_completed() && viewing_round_index == current_round && !is_tournament_ended {
                                button {
                                    class: "action-btn",
                                    onclick: handle_advance_round,
                                    "Advance to Next Round"
                                }
                            }
                        }
                    } else {
                        div {
                            class: "no-rounds",
                            p { "No rounds available. Tournament may be completed." }
                        }
                    }
                }

                Link {
                    to: Route::Home {},
                    class: "back-link",
                    "← Back to Tournament Setup"
                }
            }
        }
    }
}

#[component]
fn MatchCard(
    match_data: crate::components::Match,
    pending_scores: Signal<std::collections::HashMap<usize, (i32, i32)>>,
    points_per_round: i32,
    is_viewing_past: bool
) -> Element {
    let current_scores = pending_scores.read().get(&match_data.id).copied().unwrap_or((match_data.team1.score, match_data.team2.score));
    let (team1_score, team2_score) = current_scores;

    rsx! {
        div {
            class: "match-card pending",
            div {
                class: "match-header",
                h4 { "Match {match_data.id + 1}" }
                span { class: "court-info", "Court {match_data.court.id + 1}" }
            }
            div {
                class: "teams-container",
                div {
                    class: "team",
                    h5 { "Team 1" }
                    p { class: "team-names", "{match_data.team1.display_names()}" }
                    span { class: "final-score", "{team1_score}" }
                }
                div { class: "vs", "VS" }
                div {
                    class: "team",
                    h5 { "Team 2" }
                    p { class: "team-names", "{match_data.team2.display_names()}" }
                    span { class: "final-score", "{team2_score}" }
                }
            }
        }
    }
}
