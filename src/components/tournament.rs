use dioxus::prelude::*;
use crate::components::{Player, CourtConfig, Court, CourtType};

#[derive(Clone, PartialEq)]
pub struct Team {
    pub players: Vec<Player>,
    pub score: i32,
}

impl Team {
    pub fn new(players: Vec<Player>) -> Self {
        Self { players, score: 0 }
    }

    pub fn display_names(&self) -> String {
        self.players
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>()
            .join(" & ")
    }
}

#[derive(Clone, PartialEq)]
pub struct Match {
    pub id: usize,
    pub team1: Team,
    pub team2: Team,
    pub court: Court,
    pub is_completed: bool,
}

impl Match {
    pub fn new(id: usize, team1: Team, team2: Team, court: Court) -> Self {
        Self {
            id,
            team1,
            team2,
            court,
            is_completed: false,
        }
    }

    pub fn update_scores(&mut self, team1_score: i32, team2_score: i32) {
        self.team1.score = team1_score;
        self.team2.score = team2_score;
        self.is_completed = true;
    }
}

#[derive(Clone, PartialEq)]
pub struct Round {
    pub number: usize,
    pub matches: Vec<Match>,
}

impl Round {
    pub fn new(number: usize, matches: Vec<Match>) -> Self {
        Self { number, matches }
    }

    pub fn is_completed(&self) -> bool {
        self.matches.iter().all(|m| m.is_completed)
    }
}

#[derive(Clone, PartialEq)]
pub struct Tournament {
    pub id: i32,
    pub players: Vec<Player>,
    pub court_config: CourtConfig,
    pub rounds: Vec<Round>,
    pub current_round: usize,
}

impl Tournament {
    pub fn new(id: i32, players: Vec<Player>, court_config: CourtConfig) -> Self {
        let mut tournament = Self {
            id,
            players,
            court_config,
            rounds: Vec::new(),
            current_round: 0,
        };

        tournament.generate_first_round();
        tournament
    }

    fn generate_first_round(&mut self) {
        let courts = self.court_config.get_courts();
        let mut matches = Vec::new();
        let mut match_id = 0;

        // Simple pairing algorithm: pair players sequentially
        // For americano, we typically play doubles, so pair every 4 players
        let mut player_index = 0;

        for court in courts.iter() {
            if player_index + 3 < self.players.len() {
                let team1_players = match court.court_type {
                    CourtType::Double => vec![
                        self.players[player_index].clone(),
                        self.players[player_index + 1].clone(),
                    ],
                    CourtType::Single => vec![self.players[player_index].clone()],
                };

                let team2_players = match court.court_type {
                    CourtType::Double => vec![
                        self.players[player_index + 2].clone(),
                        self.players[player_index + 3].clone(),
                    ],
                    CourtType::Single => vec![self.players[player_index + 1].clone()],
                };

                let team1 = Team::new(team1_players);
                let team2 = Team::new(team2_players);

                matches.push(Match::new(match_id, team1, team2, court.clone()));
                match_id += 1;

                player_index += match court.court_type {
                    CourtType::Double => 4,
                    CourtType::Single => 2,
                };
            }
        }

        if !matches.is_empty() {
            self.rounds.push(Round::new(1, matches));
        }
    }

    pub fn get_current_round(&self) -> Option<&Round> {
        self.rounds.get(self.current_round)
    }

    pub fn complete_round(&mut self) {
        if let Some(round) = self.rounds.get(self.current_round) {
            if round.is_completed() {
                self.current_round += 1;
                // Generate next round if there are more players to rotate
                self.generate_next_round();
            }
        }
    }

    fn generate_next_round(&mut self) {
        let courts = self.court_config.get_courts();
        let mut matches = Vec::new();
        let mut match_id = self.rounds.iter().map(|r| r.matches.len()).sum::<usize>();

        // Simple rotation algorithm - rotate players for next round
        let mut player_index = (self.current_round * 2) % self.players.len();

        for court in courts.iter() {
            if player_index + 3 < self.players.len() {
                let team1_players = match court.court_type {
                    CourtType::Double => vec![
                        self.players[player_index].clone(),
                        self.players[(player_index + 1) % self.players.len()].clone(),
                    ],
                    CourtType::Single => vec![self.players[player_index].clone()],
                };

                let team2_players = match court.court_type {
                    CourtType::Double => vec![
                        self.players[(player_index + 2) % self.players.len()].clone(),
                        self.players[(player_index + 3) % self.players.len()].clone(),
                    ],
                    CourtType::Single => vec![self.players[(player_index + 1) % self.players.len()].clone()],
                };

                let team1 = Team::new(team1_players);
                let team2 = Team::new(team2_players);

                matches.push(Match::new(match_id, team1, team2, court.clone()));
                match_id += 1;

                player_index = (player_index + match court.court_type {
                    CourtType::Double => 4,
                    CourtType::Single => 2,
                }) % self.players.len();
            }
        }

        if !matches.is_empty() {
            self.rounds.push(Round::new(self.current_round + 1, matches));
        }
    }

    pub fn get_round(&self, round_index: usize) -> Option<&Round> {
        self.rounds.get(round_index)
    }

    pub fn get_round_mut(&mut self, round_index: usize) -> Option<&mut Round> {
        self.rounds.get_mut(round_index)
    }

    pub fn calculate_leaderboard(&self) -> Vec<PlayerStats> {
        let mut player_stats = std::collections::HashMap::new();

        // Initialize stats for all players
        for player in &self.players {
            player_stats.insert(player.id, PlayerStats {
                player: player.clone(),
                total_points: 0,
                games_played: 0,
            });
        }

        // Accumulate points and games from all completed matches
        for round in &self.rounds {
            for match_data in &round.matches {
                if match_data.is_completed {
                    // Add points for team 1 players
                    for player in &match_data.team1.players {
                        if let Some(stats) = player_stats.get_mut(&player.id) {
                            stats.total_points += match_data.team1.score;
                            stats.games_played += 1;
                        }
                    }

                    // Add points for team 2 players
                    for player in &match_data.team2.players {
                        if let Some(stats) = player_stats.get_mut(&player.id) {
                            stats.total_points += match_data.team2.score;
                            stats.games_played += 1;
                        }
                    }
                }
            }
        }

        // Convert to sorted vector
        let mut leaderboard: Vec<PlayerStats> = player_stats.into_values().collect();

        // Sort by total points (descending), then by games played (ascending for tie-breaking)
        leaderboard.sort_by(|a, b| {
            b.total_points.cmp(&a.total_points)
                .then_with(|| a.games_played.cmp(&b.games_played))
        });

        leaderboard
    }
}

#[derive(Clone, PartialEq)]
pub struct PlayerStats {
    pub player: Player,
    pub total_points: i32,
    pub games_played: usize,
}