use crate::Route;
use crate::components::{Tournament as TournamentStruct, Player, CourtConfig, PlayerStats};
use crate::{TournamentConfig, MatchmakingAlgorithmType};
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
            TournamentStruct::new(id, player_list, court_conf, tournament_config.read().matchmaking_algorithm.clone())
        } else {
            // Create empty tournament structure for display
            TournamentStruct::new(id, Vec::new(), CourtConfig { single_courts: 0, double_courts: 0 }, MatchmakingAlgorithmType::default())
        }
    });

    // Store pending scores for incomplete matches
    let mut pending_scores = use_signal(|| std::collections::HashMap::<usize, (i32, i32)>::new());

    // Track which matches have had their first score entry
    let first_entry_done = use_signal(|| std::collections::HashSet::<usize>::new());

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
                        LeaderboardScreen { tournament: tournament.read().clone() }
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
                                    first_entry_done: first_entry_done,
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
    first_entry_done: Signal<std::collections::HashSet<usize>>,
    points_per_round: i32,
    is_viewing_past: bool
) -> Element {
    let current_scores = pending_scores.read().get(&match_data.id).copied().unwrap_or((match_data.team1.score, match_data.team2.score));
    let (team1_score, team2_score) = current_scores;

    // Check if scores are invalid (don't sum to points_per_round)
    let total_points = team1_score + team2_score;
    let is_invalid = !match_data.is_completed && total_points != points_per_round && total_points > 0;

    let class_name = if match_data.is_completed {
        "match-card completed"
    } else if is_invalid {
        "match-card pending invalid"
    } else {
        "match-card pending"
    };

    rsx! {
        div {
            class: "{class_name}",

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

                    if !match_data.is_completed && !is_viewing_past {
                        input {
                            r#type: "number",
                            value: "{team1_score}",
                            min: "0",
                            oninput: move |evt| {
                                if let Ok(score) = evt.value().parse::<i32>() {
                                    pending_scores.with_mut(|scores| {
                                        scores.insert(match_data.id, (score, team2_score));
                                    });
                                }
                            },
                            onchange: move |evt| {
                                if let Ok(score) = evt.value().parse::<i32>() {
                                    let is_first_entry = !first_entry_done.read().contains(&match_data.id);

                                    pending_scores.with_mut(|scores| {
                                        // Auto-calculate complementary score only on first entry and if other team has 0
                                        let calculated_team2_score = if is_first_entry && team2_score == 0 && score > 0 {
                                            let complement = points_per_round - score;
                                            if complement >= 0 { complement } else { team2_score }
                                        } else {
                                            team2_score
                                        };
                                        scores.insert(match_data.id, (score, calculated_team2_score));
                                    });

                                    // Mark this match as having had its first entry
                                    if is_first_entry {
                                        first_entry_done.with_mut(|done| {
                                            done.insert(match_data.id);
                                        });
                                    }
                                }
                            }
                        }
                    } else {
                        span { class: "final-score", "{team1_score}" }
                    }
                }

                div { class: "vs", "VS" }

                div {
                    class: "team",
                    h5 { "Team 2" }
                    p { class: "team-names", "{match_data.team2.display_names()}" }

                    if !match_data.is_completed && !is_viewing_past {
                        input {
                            r#type: "number",
                            value: "{team2_score}",
                            min: "0",
                            oninput: move |evt| {
                                if let Ok(score) = evt.value().parse::<i32>() {
                                    pending_scores.with_mut(|scores| {
                                        scores.insert(match_data.id, (team1_score, score));
                                    });
                                }
                            },
                            onchange: move |evt| {
                                if let Ok(score) = evt.value().parse::<i32>() {
                                    let is_first_entry = !first_entry_done.read().contains(&match_data.id);

                                    pending_scores.with_mut(|scores| {
                                        // Auto-calculate complementary score only on first entry and if other team has 0
                                        let calculated_team1_score = if is_first_entry && team1_score == 0 && score > 0 {
                                            let complement = points_per_round - score;
                                            if complement >= 0 { complement } else { team1_score }
                                        } else {
                                            team1_score
                                        };
                                        scores.insert(match_data.id, (calculated_team1_score, score));
                                    });

                                    // Mark this match as having had its first entry
                                    if is_first_entry {
                                        first_entry_done.with_mut(|done| {
                                            done.insert(match_data.id);
                                        });
                                    }
                                }
                            }
                        }
                    } else {
                        span { class: "final-score", "{team2_score}" }
                    }
                }
            }

            if match_data.is_completed {
                div {
                    class: "match-completed",
                    span { "✓ Match completed" }
                }
            } else if is_invalid {
                div {
                    class: "match-invalid",
                    span { "⚠️ Invalid: Total should be {points_per_round} points (current: {total_points})" }
                }
            }
        }
    }
}

#[component]
fn LeaderboardScreen(tournament: TournamentStruct) -> Element {
    let leaderboard = tournament.calculate_leaderboard();

    rsx! {
        div {
            class: "leaderboard-screen",

            div {
                class: "leaderboard-header",
                h1 { "🏆 Tournament Results" }
                p { "Final leaderboard showing total points and games played" }
                div {
                    class: "tournament-summary",
                    span { "Total Rounds: {tournament.rounds.len()}" }
                    span { "Players: {tournament.players.len()}" }
                }
            }

            div {
                class: "leaderboard-container",
                h2 { "Final Rankings" }

                div {
                    class: "leaderboard-table",

                    // Table header
                    div {
                        class: "leaderboard-row header",
                        div { class: "rank-cell", "Rank" }
                        div { class: "name-cell", "Player" }
                        div { class: "points-cell", "Total Points" }
                        div { class: "games-cell", "Games Played" }
                        div { class: "avg-cell", "Avg Points" }
                    }

                    // Player rows
                    for (index, stats) in leaderboard.iter().enumerate() {
                        div {
                            key: "{stats.player.id}",
                            class: if index == 0 { "leaderboard-row winner" } else { "leaderboard-row" },

                            div {
                                class: "rank-cell",
                                if index == 0 {
                                    span { class: "trophy", "🥇" }
                                } else if index == 1 {
                                    span { class: "trophy", "🥈" }
                                } else if index == 2 {
                                    span { class: "trophy", "🥉" }
                                } else {
                                    span { "{index + 1}" }
                                }
                            }

                            div { class: "name-cell", "{stats.player.name}" }
                            div { class: "points-cell", "{stats.total_points}" }
                            div { class: "games-cell", "{stats.games_played}" }
                            div {
                                class: "avg-cell",
                                if stats.games_played > 0 {
                                    "{(stats.total_points as f64 / stats.games_played as f64):.1}"
                                } else {
                                    "0.0"
                                }
                            }
                        }
                    }
                }
            }

            div {
                class: "leaderboard-actions",
                Link {
                    to: Route::Home {},
                    class: "new-tournament-btn",
                    onclick: move |_| {
                        // Reset tournament ended state when starting new tournament
                        // This will be handled by navigating to home page
                    },
                    "Start New Tournament"
                }
            }
        }
    }
}
