use dioxus::prelude::*;

#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    pub id: usize,
    pub name: String,
}

#[component]
pub fn PlayerManager(players: Signal<Vec<Player>>) -> Element {
    let mut new_player_name = use_signal(|| String::new());

    let add_player = move || {
        let name = new_player_name().trim().to_string();
        if !name.is_empty() {
            let new_id = players().len();
            players.write().push(Player { id: new_id, name });
            new_player_name.set(String::new());
        }
    };

    let remove_player = move |id: usize| {
        players.write().retain(|p| p.id != id);
    };
    let player_card = players.iter().map(|player| {
        let player_id = player.id;
        rsx! {
            div {
                key: "{player.id}",
                class: "player-item",
                span { "{player.name}" }
                button {
                    class: "remove-btn",
                    onclick: move |_| remove_player.clone()(player_id),
                    "Remove"
                }
            }
        }
    });

    rsx! {
        div {
            class: "player-manager",
            h2 { "Players" }

            div {
                class: "add-player",
                input {
                    r#type: "text",
                    placeholder: "Enter player name",
                    value: "{new_player_name}",
                    oninput: move |event| {
                        new_player_name.set(event.value());
                    },
                    onkeypress: move |event| {
                        if event.key() == Key::Enter {
                            add_player.clone()();
                        }
                    }
                }
                button {
                    onclick: move |_| add_player.clone()(),
                    "Add Player"
                }
            }

            div {
                class: "player-list",
                for element in player_card
                {
                    {element}
                }
            }

            p {
                class: "player-count",
                "Total players: {players.read().len()}"
            }
        }
    }
}
