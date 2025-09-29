use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
pub enum CourtType {
    Single,
    Double,
}

#[derive(Clone, PartialEq)]
pub struct Court {
    pub id: usize,
    pub court_type: CourtType,
}

#[derive(Clone, PartialEq)]
pub struct CourtConfig {
    pub single_courts: usize,
    pub double_courts: usize,
}

impl CourtConfig {
    pub fn total_courts(&self) -> usize {
        self.single_courts + self.double_courts
    }

    pub fn get_courts(&self) -> Vec<Court> {
        let mut courts = Vec::new();
        let mut id = 0;

        for _ in 0..self.single_courts {
            courts.push(Court {
                id,
                court_type: CourtType::Single,
            });
            id += 1;
        }

        for _ in 0..self.double_courts {
            courts.push(Court {
                id,
                court_type: CourtType::Double,
            });
            id += 1;
        }

        courts
    }
}

#[component]
pub fn CourtManager(
    court_config: Signal<CourtConfig>,
) -> Element {
    rsx! {
        div {
            class: "court-manager",
            h2 { "Court Configuration" }

            div {
                class: "court-controls",
                div {
                    class: "court-type",
                    label {
                        "Single Courts: "
                        input {
                            r#type: "number",
                            min: "0",
                            max: "20",
                            value: "{court_config.read().single_courts}",
                            oninput: move |event| {
                                if let Ok(value) = event.value().parse::<usize>() {
                                    court_config.write().single_courts = value;
                                }
                            }
                        }
                    }
                }

                div {
                    class: "court-type",
                    label {
                        "Double Courts: "
                        input {
                            r#type: "number",
                            min: "0",
                            max: "20",
                            value: "{court_config.read().double_courts}",
                            oninput: move |event| {
                                if let Ok(value) = event.value().parse::<usize>() {
                                    court_config.write().double_courts = value;
                                }
                            }
                        }
                    }
                }
            }

            div {
                class: "court-summary",
                p { "Total Courts: {court_config.read().total_courts()}" }
                p { "Single Courts: {court_config.read().single_courts}" }
                p { "Double Courts: {court_config.read().double_courts}" }
            }

            if court_config.read().total_courts() > 0 {
                div {
                    class: "court-list",
                    h3 { "Courts:" }
                    for court in court_config.read().get_courts() {
                        div {
                            key: "{court.id}",
                            class: "court-item",
                            match court.court_type {
                                CourtType::Single => format!("Court {} (Single)", court.id + 1),
                                CourtType::Double => format!("Court {} (Double)", court.id + 1),
                            }
                        }
                    }
                }
            }
        }
    }
}
