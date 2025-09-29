use crate::Route;
use dioxus::prelude::*;

const NAVBAR_CSS: Asset = asset!("/assets/styling/navbar.css");

/// The Navbar component that will be rendered on all pages of our tournament app since every page is under the layout.
///
/// This layout component wraps the UI of all routes in a common navbar. The contents of each route
/// will be rendered under the outlet inside this component
#[component]
pub fn Navbar() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: NAVBAR_CSS }

        nav {
            id: "navbar",
            div {
                class: "nav-brand",
                Link {
                    to: Route::Home {},
                    class: "brand-link",
                    "🎾 Americano Planner"
                }
            }
            div {
                class: "nav-links",
                Link {
                    to: Route::Home {},
                    class: "nav-link",
                    "New Tournament"
                }
            }
        }

        // The `Outlet` component is used to render the next component inside the layout. In this case, it will render
        // the [`Home`] or [`Tournament`] component depending on the current route.
        Outlet::<Route> {}
    }
}
