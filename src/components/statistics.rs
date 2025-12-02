use crate::AppDataContext;
use leptos::prelude::*;
use uuid::Uuid;

#[component]
pub fn DeckStatistics(deck_id: Uuid) -> impl IntoView {
    let app_data = expect_context::<AppDataContext>();

    let stats = move || app_data.data.get().deck_stats(deck_id);

    let cards = move || {
        app_data
            .data
            .get()
            .cards
            .iter()
            .filter(|card| card.deck_id == deck_id)
            .cloned()
            .collect::<Vec<_>>()
    };

    let average_ease = move || {
        let card_list = cards();
        if card_list.is_empty() {
            return 0.0;
        }
        let total_ease: f64 = card_list
            .iter()
            .map(|card| card.review_data.ease_factor)
            .sum();
        total_ease / card_list.len() as f64
    };

    let total_reviews = move || {
        cards()
            .iter()
            .map(|card| card.review_data.total_reviews)
            .sum::<u32>()
    };

    let correct_reviews = move || {
        cards()
            .iter()
            .map(|card| card.review_data.correct_reviews)
            .sum::<u32>()
    };

    let retention_rate = move || {
        let total = total_reviews();
        let correct = correct_reviews();
        if total == 0 {
            return 0.0;
        }
        (correct as f64 / total as f64) * 100.0
    };

    view! {
        <div class="bg-white dark:bg-gray-800 rounded-xl shadow-lg p-6">
            <h3 class="text-lg font-bold text-gray-900 dark:text-white mb-4">"Deck Statistics"</h3>

            <div class="grid grid-cols-2 md:grid-cols-4 gap-4 mb-6">
                <StatCard label="Total Cards" value=move || stats().total.to_string() color="blue"/>
                <StatCard label="Due Now" value=move || stats().due.to_string() color="orange"/>
                <StatCard label="New" value=move || stats().new.to_string() color="green"/>
                <StatCard label="Mature" value=move || stats().mature.to_string() color="purple"/>
            </div>

            <div class="grid grid-cols-2 md:grid-cols-3 gap-4">
                <div class="p-4 bg-gray-50 dark:bg-gray-700/50 rounded-lg">
                    <div class="text-sm text-gray-500 dark:text-gray-400">"Total Reviews"</div>
                    <div class="text-2xl font-bold text-gray-900 dark:text-white">
                        {move || total_reviews().to_string()}
                    </div>
                </div>
                <div class="p-4 bg-gray-50 dark:bg-gray-700/50 rounded-lg">
                    <div class="text-sm text-gray-500 dark:text-gray-400">"Retention Rate"</div>
                    <div class="text-2xl font-bold text-gray-900 dark:text-white">
                        {move || format!("{:.1}%", retention_rate())}
                    </div>
                </div>
                <div class="p-4 bg-gray-50 dark:bg-gray-700/50 rounded-lg">
                    <div class="text-sm text-gray-500 dark:text-gray-400">"Average Ease"</div>
                    <div class="text-2xl font-bold text-gray-900 dark:text-white">
                        {move || format!("{:.2}", average_ease())}
                    </div>
                </div>
            </div>

            <div class="mt-6">
                <div class="text-sm text-gray-500 dark:text-gray-400 mb-2">"Card Distribution"</div>
                <div class="flex h-4 rounded-full overflow-hidden bg-gray-200 dark:bg-gray-700">
                    <CardDistributionBar
                        percentage=move || {
                            let total = stats().total;
                            if total == 0 { 0.0 } else { (stats().new as f64 / total as f64) * 100.0 }
                        }

                        color="bg-blue-500"
                    />
                    <CardDistributionBar
                        percentage=move || {
                            let total = stats().total;
                            if total == 0 {
                                0.0
                            } else {
                                (stats().learning as f64 / total as f64) * 100.0
                            }
                        }

                        color="bg-orange-500"
                    />
                    <CardDistributionBar
                        percentage=move || {
                            let total = stats().total;
                            if total == 0 {
                                0.0
                            } else {
                                (stats().mature as f64 / total as f64) * 100.0
                            }
                        }

                        color="bg-green-500"
                    />
                </div>
                <div class="flex justify-between text-xs text-gray-500 dark:text-gray-400 mt-1">
                    <span class="flex items-center gap-1">
                        <span class="w-2 h-2 bg-blue-500 rounded-full"></span>
                        "New"
                    </span>
                    <span class="flex items-center gap-1">
                        <span class="w-2 h-2 bg-orange-500 rounded-full"></span>
                        "Learning"
                    </span>
                    <span class="flex items-center gap-1">
                        <span class="w-2 h-2 bg-green-500 rounded-full"></span>
                        "Mature"
                    </span>
                </div>
            </div>
        </div>
    }
}

#[component]
fn StatCard<F>(label: &'static str, value: F, color: &'static str) -> impl IntoView
where
    F: Fn() -> String + Copy + Send + Sync + 'static,
{
    let bg_class = match color {
        "blue" => "bg-blue-50 dark:bg-blue-900/20",
        "orange" => "bg-orange-50 dark:bg-orange-900/20",
        "green" => "bg-green-50 dark:bg-green-900/20",
        "purple" => "bg-purple-50 dark:bg-purple-900/20",
        _ => "bg-gray-50 dark:bg-gray-700/50",
    };

    let text_class = match color {
        "blue" => "text-blue-600 dark:text-blue-400",
        "orange" => "text-orange-600 dark:text-orange-400",
        "green" => "text-green-600 dark:text-green-400",
        "purple" => "text-purple-600 dark:text-purple-400",
        _ => "text-gray-600 dark:text-gray-400",
    };

    view! {
        <div class=format!("p-4 rounded-lg text-center {}", bg_class)>
            <div class=format!("text-2xl font-bold {}", text_class)>{value}</div>
            <div class="text-xs text-gray-500 dark:text-gray-400">{label}</div>
        </div>
    }
}

#[component]
fn CardDistributionBar<F>(percentage: F, color: &'static str) -> impl IntoView
where
    F: Fn() -> f64 + Copy + Send + Sync + 'static,
{
    view! {
        <div class=format!("{} transition-all duration-300", color) style=move || format!("width: {}%", percentage())/>
    }
}
