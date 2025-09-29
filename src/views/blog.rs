use crate::Route;
use dioxus::prelude::*;

const TOURNAMENT_CSS: Asset = asset!("/assets/styling/tournament.css");

/// The Tournament page component that will be rendered when the current route is `[Route::Tournament]`
///
/// The component takes an `id` prop of type `i32` from the route enum representing the tournament ID.
#[component]
pub fn Tournament(id: i32) -> Element {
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
                    p { "Tournament is in progress..." }
                }

                div {
                    class: "tournament-actions",
                    button {
                        class: "action-btn",
                        "Generate Next Round"
                    }
                    button {
                        class: "action-btn secondary",
                        "View Results"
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
