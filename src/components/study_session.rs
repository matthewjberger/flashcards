use crate::components::card_flip::FlipCard;
use crate::models::{Card, ReviewQuality, StudySessionStats};
use crate::spaced_repetition::{get_interval_preview, review_card};
use crate::AppDataContext;
use leptos::prelude::*;
use uuid::Uuid;

#[component]
pub fn StudySession(deck_id: Uuid) -> impl IntoView {
    let app_data = expect_context::<AppDataContext>();

    let (current_index, set_current_index) = signal(0usize);
    let (is_flipped, set_is_flipped) = signal(false);
    let (session_stats, set_session_stats) = signal(StudySessionStats::default());
    let (session_complete, set_session_complete) = signal(false);

    let due_cards = move || {
        let data = app_data.data.get();
        data.cards
            .iter()
            .filter(|card| card.deck_id == deck_id && card.is_due())
            .cloned()
            .collect::<Vec<Card>>()
    };

    let current_card = move || {
        let cards = due_cards();
        let index = current_index.get();
        if index < cards.len() {
            Some(cards[index].clone())
        } else {
            None
        }
    };

    let total_due = move || due_cards().len();
    let remaining = move || {
        let total = total_due();
        let current = current_index.get();
        total.saturating_sub(current)
    };

    let flip_card = move || {
        set_is_flipped.update(|flipped| *flipped = !*flipped);
    };

    let answer_card = move |quality: ReviewQuality| {
        if let Some(card) = current_card() {
            app_data.update(|data| {
                if let Some(card_mut) = data.get_card_mut(card.id) {
                    review_card(card_mut, quality);
                }
            });

            set_session_stats.update(|stats| {
                stats.record_review(quality);
            });

            set_is_flipped.set(false);

            let next_index = current_index.get() + 1;
            if next_index >= total_due() {
                set_session_complete.set(true);
            } else {
                set_current_index.set(next_index);
            }
        }
    };

    let deck_name = move || {
        app_data
            .data
            .get()
            .get_deck(deck_id)
            .map(|deck| deck.name.clone())
            .unwrap_or_else(|| "Unknown Deck".to_string())
    };

    view! {
        <div class="max-w-3xl mx-auto">
            <Show
                when=move || !session_complete.get()
                fallback=move || {
                    let stats = session_stats.get();
                    view! { <SessionComplete stats=stats deck_id=deck_id/> }
                }
            >
                <Show
                    when=move || current_card().is_some()
                    fallback=move || {
                        view! {
                            <div class="text-center py-16">
                                <div class="w-24 h-24 mx-auto mb-6 bg-green-100 dark:bg-green-900/30 rounded-full flex items-center justify-center">
                                    <svg
                                        class="w-12 h-12 text-green-600 dark:text-green-400"
                                        fill="none"
                                        stroke="currentColor"
                                        viewBox="0 0 24 24"
                                    >
                                        <path
                                            stroke-linecap="round"
                                            stroke-linejoin="round"
                                            stroke-width="2"
                                            d="M5 13l4 4L19 7"
                                        />
                                    </svg>
                                </div>
                                <h2 class="text-2xl font-bold text-gray-900 dark:text-white mb-2">
                                    "No cards due!"
                                </h2>
                                <p class="text-gray-600 dark:text-gray-400 mb-6">
                                    "All cards in this deck have been reviewed. Check back later!"
                                </p>
                                <a
                                    href="/"
                                    class="inline-flex items-center px-6 py-3 bg-blue-600 hover:bg-blue-700 text-white rounded-lg transition-colors font-medium"
                                >
                                    "Back to Decks"
                                </a>
                            </div>
                        }
                    }
                >
                    {move || {
                        let card = current_card().unwrap();
                        let card_for_preview = card.clone();
                        view! {
                            <div class="mb-6">
                                <div class="flex items-center justify-between mb-2">
                                    <h1 class="text-xl font-bold text-gray-900 dark:text-white">
                                        {deck_name()}
                                    </h1>
                                    <span class="text-sm text-gray-500 dark:text-gray-400">
                                        {move || {
                                            format!("{} cards remaining", remaining())
                                        }}

                                    </span>
                                </div>

                                <div class="w-full bg-gray-200 dark:bg-gray-700 rounded-full h-2">
                                    <div
                                        class="bg-blue-600 h-2 rounded-full transition-all duration-300"
                                        style=move || {
                                            let total = total_due();
                                            let current = current_index.get();
                                            let progress = if total > 0 {
                                                (current as f64 / total as f64) * 100.0
                                            } else {
                                                0.0
                                            };
                                            format!("width: {}%", progress)
                                        }
                                    />
                                </div>
                            </div>

                            <FlipCard
                                card=card.clone()
                                is_flipped=is_flipped
                                on_flip=flip_card
                            />

                            <Show when=move || is_flipped.get()>
                                <div class="mt-8">
                                    <p class="text-center text-sm text-gray-500 dark:text-gray-400 mb-4">
                                        "How well did you know this?"
                                    </p>
                                    <div class="grid grid-cols-4 gap-3">
                                        <AnswerButton
                                            quality=ReviewQuality::Again
                                            label="Again"
                                            interval=get_interval_preview(
                                                &card_for_preview.review_data,
                                                ReviewQuality::Again,
                                            )

                                            color="red"
                                            on_click=move || answer_card(ReviewQuality::Again)
                                        />
                                        <AnswerButton
                                            quality=ReviewQuality::Hard
                                            label="Hard"
                                            interval=get_interval_preview(
                                                &card_for_preview.review_data,
                                                ReviewQuality::Hard,
                                            )

                                            color="orange"
                                            on_click=move || answer_card(ReviewQuality::Hard)
                                        />
                                        <AnswerButton
                                            quality=ReviewQuality::Good
                                            label="Good"
                                            interval=get_interval_preview(
                                                &card_for_preview.review_data,
                                                ReviewQuality::Good,
                                            )

                                            color="green"
                                            on_click=move || answer_card(ReviewQuality::Good)
                                        />
                                        <AnswerButton
                                            quality=ReviewQuality::Easy
                                            label="Easy"
                                            interval=get_interval_preview(
                                                &card_for_preview.review_data,
                                                ReviewQuality::Easy,
                                            )

                                            color="blue"
                                            on_click=move || answer_card(ReviewQuality::Easy)
                                        />
                                    </div>
                                </div>
                            </Show>
                        }
                    }}
                </Show>
            </Show>
        </div>
    }
}

#[component]
fn AnswerButton(
    quality: ReviewQuality,
    label: &'static str,
    interval: String,
    color: &'static str,
    on_click: impl Fn() + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let _ = quality;
    let button_classes = match color {
        "red" => "bg-red-100 hover:bg-red-200 text-red-700 dark:bg-red-900/30 dark:hover:bg-red-900/50 dark:text-red-400",
        "orange" => "bg-orange-100 hover:bg-orange-200 text-orange-700 dark:bg-orange-900/30 dark:hover:bg-orange-900/50 dark:text-orange-400",
        "green" => "bg-green-100 hover:bg-green-200 text-green-700 dark:bg-green-900/30 dark:hover:bg-green-900/50 dark:text-green-400",
        "blue" => "bg-blue-100 hover:bg-blue-200 text-blue-700 dark:bg-blue-900/30 dark:hover:bg-blue-900/50 dark:text-blue-400",
        _ => "bg-gray-100 hover:bg-gray-200 text-gray-700 dark:bg-gray-700 dark:hover:bg-gray-600 dark:text-gray-300",
    };

    view! {
        <button
            on:click=move |_| on_click()
            class=format!(
                "py-3 px-4 rounded-lg transition-colors font-medium flex flex-col items-center {}",
                button_classes,
            )
        >

            <span class="text-sm">{label}</span>
            <span class="text-xs opacity-75">{interval}</span>
        </button>
    }
}

#[component]
fn SessionComplete(stats: StudySessionStats, deck_id: Uuid) -> impl IntoView {
    let deck_url = format!("/deck/{}", deck_id);

    view! {
        <div class="text-center py-12">
            <div class="w-24 h-24 mx-auto mb-6 bg-green-100 dark:bg-green-900/30 rounded-full flex items-center justify-center">
                <svg
                    class="w-12 h-12 text-green-600 dark:text-green-400"
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                >
                    <path
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        stroke-width="2"
                        d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z"
                    />
                </svg>
            </div>

            <h2 class="text-2xl font-bold text-gray-900 dark:text-white mb-2">
                "Session Complete!"
            </h2>
            <p class="text-gray-600 dark:text-gray-400 mb-8">
                "Great job! Here's how you did:"
            </p>

            <div class="bg-white dark:bg-gray-800 rounded-xl shadow-lg p-6 max-w-md mx-auto mb-8">
                <div class="grid grid-cols-2 gap-4 mb-6">
                    <div class="text-center">
                        <div class="text-3xl font-bold text-gray-900 dark:text-white">
                            {stats.cards_reviewed}
                        </div>
                        <div class="text-sm text-gray-500 dark:text-gray-400">"Cards Reviewed"</div>
                    </div>
                    <div class="text-center">
                        <div class="text-3xl font-bold text-green-600 dark:text-green-400">
                            {format!("{:.0}%", stats.accuracy_percentage())}
                        </div>
                        <div class="text-sm text-gray-500 dark:text-gray-400">"Accuracy"</div>
                    </div>
                </div>

                <div class="grid grid-cols-4 gap-2 text-center text-sm">
                    <div class="p-2 bg-red-50 dark:bg-red-900/20 rounded-lg">
                        <div class="font-bold text-red-600 dark:text-red-400">{stats.again_count}</div>
                        <div class="text-xs text-gray-500 dark:text-gray-400">"Again"</div>
                    </div>
                    <div class="p-2 bg-orange-50 dark:bg-orange-900/20 rounded-lg">
                        <div class="font-bold text-orange-600 dark:text-orange-400">
                            {stats.hard_count}
                        </div>
                        <div class="text-xs text-gray-500 dark:text-gray-400">"Hard"</div>
                    </div>
                    <div class="p-2 bg-green-50 dark:bg-green-900/20 rounded-lg">
                        <div class="font-bold text-green-600 dark:text-green-400">
                            {stats.good_count}
                        </div>
                        <div class="text-xs text-gray-500 dark:text-gray-400">"Good"</div>
                    </div>
                    <div class="p-2 bg-blue-50 dark:bg-blue-900/20 rounded-lg">
                        <div class="font-bold text-blue-600 dark:text-blue-400">
                            {stats.easy_count}
                        </div>
                        <div class="text-xs text-gray-500 dark:text-gray-400">"Easy"</div>
                    </div>
                </div>
            </div>

            <div class="flex gap-4 justify-center">
                <a
                    href="/"
                    class="px-6 py-3 bg-gray-100 dark:bg-gray-700 hover:bg-gray-200 dark:hover:bg-gray-600 text-gray-900 dark:text-white rounded-lg transition-colors font-medium"
                >
                    "Back to Decks"
                </a>
                <a
                    href=deck_url
                    class="px-6 py-3 bg-blue-600 hover:bg-blue-700 text-white rounded-lg transition-colors font-medium"
                >
                    "View Deck"
                </a>
            </div>
        </div>
    }
}
