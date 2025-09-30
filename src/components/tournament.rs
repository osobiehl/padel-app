use crate::components::{Player, CourtConfig, Court};
use crate::matchmaking::{MatchmakingAlgorithm, AmericanoMatchmaking, MexicanoMatchmaking};
use crate::MatchmakingAlgorithmType;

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
    pub matchmaking_algorithm: MatchmakingAlgorithmType,
}

impl Tournament {
    pub fn new(id: i32, players: Vec<Player>, court_config: CourtConfig, matchmaking_algorithm: MatchmakingAlgorithmType) -> Self {
        let mut tournament = Self {
            id,
            players,
            court_config,
            rounds: Vec::new(),
            current_round: 0,
            matchmaking_algorithm,
        };

        tournament.generate_first_round();
        tournament
    }

    fn generate_first_round(&mut self) {
        let courts = self.court_config.get_courts();
        let matches = match &self.matchmaking_algorithm {
            MatchmakingAlgorithmType::Americano => {
                let matchmaker = AmericanoMatchmaking::default();
                matchmaker.generate_matches(&self.players, &courts, &[], 1)
            },
            MatchmakingAlgorithmType::Mexicano => {
                let matchmaker = MexicanoMatchmaking::default();
                matchmaker.generate_matches(&self.players, &courts, &[], 1)
            },
        };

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
        let matches = match &self.matchmaking_algorithm {
            MatchmakingAlgorithmType::Americano => {
                let matchmaker = AmericanoMatchmaking::default();
                matchmaker.generate_matches(&self.players, &courts, &self.rounds, self.current_round + 1)
            },
            MatchmakingAlgorithmType::Mexicano => {
                let matchmaker = MexicanoMatchmaking::default();
                matchmaker.generate_matches(&self.players, &courts, &self.rounds, self.current_round + 1)
            },
        };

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::{CourtType};

    // Helper function to create test players
    fn create_test_players(count: usize) -> Vec<Player> {
        (0..count)
            .map(|i| Player {
                id: i,
                name: format!("Player {}", i + 1),
            })
            .collect()
    }

    // Helper function to create test courts
    fn create_test_court() -> CourtConfig {
        CourtConfig {
            single_courts: 0,
            double_courts: 1,
        }
    }

    #[test]
    fn test_tournament_with_americano_algorithm() {
        let players = create_test_players(4);
        let court_config = create_test_court();

        let tournament = Tournament::new(1, players, court_config, MatchmakingAlgorithmType::Americano);

        assert_eq!(tournament.matchmaking_algorithm, MatchmakingAlgorithmType::Americano);
        assert_eq!(tournament.rounds.len(), 1);
        assert!(!tournament.rounds[0].matches.is_empty());
    }

    #[test]
    fn test_tournament_with_mexicano_algorithm() {
        let players = create_test_players(4);
        let court_config = create_test_court();

        let tournament = Tournament::new(1, players, court_config, MatchmakingAlgorithmType::Mexicano);

        assert_eq!(tournament.matchmaking_algorithm, MatchmakingAlgorithmType::Mexicano);
        assert_eq!(tournament.rounds.len(), 1);
        assert!(!tournament.rounds[0].matches.is_empty());
    }

    #[test]
    fn test_algorithm_switching_creates_different_tournaments() {
        let players = create_test_players(6);
        let court_config = create_test_court();

        let americano_tournament = Tournament::new(1, players.clone(), court_config.clone(), MatchmakingAlgorithmType::Americano);
        let mexicano_tournament = Tournament::new(1, players, court_config, MatchmakingAlgorithmType::Mexicano);

        // Both should create tournaments successfully
        assert_eq!(americano_tournament.rounds.len(), 1);
        assert_eq!(mexicano_tournament.rounds.len(), 1);

        // They should use different algorithms
        assert_eq!(americano_tournament.matchmaking_algorithm, MatchmakingAlgorithmType::Americano);
        assert_eq!(mexicano_tournament.matchmaking_algorithm, MatchmakingAlgorithmType::Mexicano);
    }
}

#[derive(Clone, PartialEq)]
pub struct PlayerStats {
    pub player: Player,
    pub total_points: i32,
    pub games_played: usize,
}