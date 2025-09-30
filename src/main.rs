// The dioxus prelude contains a ton of common items used in dioxus apps. It's a good idea to import wherever you
// need dioxus
use components::{CourtConfig, Player};
use dioxus::prelude::*;

use views::{Home, Navbar, Tournament};

#[derive(Debug, Clone, PartialEq)]
pub enum MatchmakingAlgorithmType {
    Americano,
    Mexicano,
}

impl Default for MatchmakingAlgorithmType {
    fn default() -> Self {
        Self::Americano
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TournamentConfig {
    pub points_per_round: i32,
    pub is_ended: bool,
    pub matchmaking_algorithm: MatchmakingAlgorithmType,
}

/// Define a components module that contains all shared components for our app.
mod components;
/// Define a matchmaking module that contains algorithms for generating tournament matches.
mod matchmaking;
/// Define a views module that contains the UI for all Layouts and Routes for our app.
mod views;

/// The Route enum is used to define the structure of internal routes in our app. All route enums need to derive
/// the [`Routable`] trait, which provides the necessary methods for the router to work.
///
/// Each variant represents a different URL pattern that can be matched by the router. If that pattern is matched,
/// the components for that route will be rendered.
#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    // The layout attribute defines a wrapper for all routes under the layout. Layouts are great for wrapping
    // many routes with a common UI like a navbar.
    #[layout(Navbar)]
        // Main tournament planning page
        #[route("/")]
        Home {},
        // Tournament management page for viewing/editing tournaments
        #[route("/tournament/:id")]
        Tournament { id: i32 },
}

// We can import assets in dioxus with the `asset!` macro. This macro takes a path to an asset relative to the crate root.
// The macro returns an `Asset` type that will display as the path to the asset in the browser or a local path in desktop bundles.
const FAVICON: Asset = asset!("/assets/favicon.ico");
// The asset macro also minifies some assets like CSS and JS to make bundled smaller
const MAIN_CSS: Asset = asset!("/assets/styling/main.css");

fn main() {
    // The `launch` function is the main entry point for a dioxus app. It takes a component and renders it with the platform feature
    // you have enabled
    dioxus::launch(App);
}

/// App is the main component of our app. Components are the building blocks of dioxus apps. Each component is a function
/// that takes some props and returns an Element. In this case, App takes no props because it is the root of our app.
///
/// Components should be annotated with `#[component]` to support props, better error messages, and autocomplete
#[component]
fn App() -> Element {
    // Create global signals for tournament configuration
    let players = use_signal(|| Vec::<Player>::new());
    let court_config = use_signal(|| CourtConfig {
        single_courts: 1,
        double_courts: 2,
    });
    let tournament_config = use_signal(|| TournamentConfig {
        points_per_round: 21,
        is_ended: false,
        matchmaking_algorithm: MatchmakingAlgorithmType::default(),
    });

    // Provide global context for tournament configuration
    use_context_provider(|| players);
    use_context_provider(|| court_config);
    use_context_provider(|| tournament_config);

    // The `rsx!` macro lets us define HTML inside of rust. It expands to an Element with all of our HTML inside.
    rsx! {
        // In addition to element and text (which we will see later), rsx can contain other components. In this case,
        // we are using the `document::Link` component to add a link to our favicon and main CSS file into the head of our app.
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }

        // The router component renders the route enum we defined above. It will handle synchronization of the URL and render
        // the layouts and components for the active route.
        Router::<Route> {}
    }
}
