use crate::models::Card;
use crate::AppDataContext;
use chrono::Utc;
use leptos::prelude::*;
use uuid::Uuid;

#[component]
pub fn CreateCardModal(
    deck_id: Uuid,
    show: ReadSignal<bool>,
    on_close: impl Fn() + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let app_data = expect_context::<AppDataContext>();
    let (front, set_front) = signal(String::new());
    let (back, set_back) = signal(String::new());

    let create_card = move |_| {
        let card_front = front.get();
        let card_back = back.get();
        if card_front.is_empty() || card_back.is_empty() {
            return;
        }

        let card = Card::new(deck_id, card_front, card_back);
        app_data.update(|data| {
            data.add_card(card);
        });

        set_front.set(String::new());
        set_back.set(String::new());
        on_close();
    };

    let handle_backdrop_click = move |_| {
        on_close();
    };

    view! {
        <Show when=move || show.get()>
            <div
                class="fixed inset-0 z-50 flex items-center justify-center bg-black/50"
                on:click=handle_backdrop_click
            >
                <div
                    class="bg-white dark:bg-gray-800 rounded-xl shadow-2xl p-6 w-full max-w-lg mx-4"
                    on:click=|event| event.stop_propagation()
                >
                    <h2 class="text-2xl font-bold text-gray-900 dark:text-white mb-6">
                        "Add New Card"
                    </h2>

                    <div class="space-y-4">
                        <div>
                            <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                                "Front"
                            </label>
                            <textarea
                                prop:value=move || front.get()
                                on:input=move |event| set_front.set(event_target_value(&event))
                                placeholder="Enter the question or prompt..."
                                rows="3"
                                class="w-full px-4 py-2 rounded-lg border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white focus:ring-2 focus:ring-blue-500 focus:border-transparent resize-none"
                            />
                        </div>

                        <div>
                            <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                                "Back"
                            </label>
                            <textarea
                                prop:value=move || back.get()
                                on:input=move |event| set_back.set(event_target_value(&event))
                                placeholder="Enter the answer..."
                                rows="3"
                                class="w-full px-4 py-2 rounded-lg border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white focus:ring-2 focus:ring-blue-500 focus:border-transparent resize-none"
                            />
                        </div>
                    </div>

                    <div class="flex gap-3 mt-6">
                        <button
                            on:click=move |_| on_close()
                            class="flex-1 py-2 px-4 bg-gray-100 dark:bg-gray-700 hover:bg-gray-200 dark:hover:bg-gray-600 text-gray-900 dark:text-white rounded-lg transition-colors font-medium"
                        >
                            "Cancel"
                        </button>
                        <button
                            on:click=create_card
                            disabled=move || front.get().is_empty() || back.get().is_empty()
                            class="flex-1 py-2 px-4 bg-blue-600 hover:bg-blue-700 disabled:bg-blue-400 disabled:cursor-not-allowed text-white rounded-lg transition-colors font-medium"
                        >
                            "Add Card"
                        </button>
                    </div>
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn EditCardModal(
    card_id: Uuid,
    show: ReadSignal<bool>,
    on_close: impl Fn() + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let app_data = expect_context::<AppDataContext>();

    let card = move || {
        app_data
            .data
            .get()
            .cards
            .iter()
            .find(|card| card.id == card_id)
            .cloned()
    };

    let (front, set_front) = signal(String::new());
    let (back, set_back) = signal(String::new());

    Effect::new(move || {
        if show.get() {
            if let Some(current_card) = card() {
                set_front.set(current_card.front.clone());
                set_back.set(current_card.back.clone());
            }
        }
    });

    let save_card = move |_| {
        let card_front = front.get();
        let card_back = back.get();
        if card_front.is_empty() || card_back.is_empty() {
            return;
        }

        app_data.update(|data| {
            if let Some(card) = data.get_card_mut(card_id) {
                card.front = card_front;
                card.back = card_back;
                card.updated_at = Utc::now();
            }
        });

        on_close();
    };

    let handle_backdrop_click = move |_| {
        on_close();
    };

    view! {
        <Show when=move || show.get()>
            <div
                class="fixed inset-0 z-50 flex items-center justify-center bg-black/50"
                on:click=handle_backdrop_click
            >
                <div
                    class="bg-white dark:bg-gray-800 rounded-xl shadow-2xl p-6 w-full max-w-lg mx-4"
                    on:click=|event| event.stop_propagation()
                >
                    <h2 class="text-2xl font-bold text-gray-900 dark:text-white mb-6">"Edit Card"</h2>

                    <div class="space-y-4">
                        <div>
                            <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                                "Front"
                            </label>
                            <textarea
                                prop:value=move || front.get()
                                on:input=move |event| set_front.set(event_target_value(&event))
                                rows="3"
                                class="w-full px-4 py-2 rounded-lg border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white focus:ring-2 focus:ring-blue-500 focus:border-transparent resize-none"
                            />
                        </div>

                        <div>
                            <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                                "Back"
                            </label>
                            <textarea
                                prop:value=move || back.get()
                                on:input=move |event| set_back.set(event_target_value(&event))
                                rows="3"
                                class="w-full px-4 py-2 rounded-lg border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white focus:ring-2 focus:ring-blue-500 focus:border-transparent resize-none"
                            />
                        </div>
                    </div>

                    <div class="flex gap-3 mt-6">
                        <button
                            on:click=move |_| on_close()
                            class="flex-1 py-2 px-4 bg-gray-100 dark:bg-gray-700 hover:bg-gray-200 dark:hover:bg-gray-600 text-gray-900 dark:text-white rounded-lg transition-colors font-medium"
                        >
                            "Cancel"
                        </button>
                        <button
                            on:click=save_card
                            disabled=move || front.get().is_empty() || back.get().is_empty()
                            class="flex-1 py-2 px-4 bg-blue-600 hover:bg-blue-700 disabled:bg-blue-400 disabled:cursor-not-allowed text-white rounded-lg transition-colors font-medium"
                        >
                            "Save"
                        </button>
                    </div>
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn CardListItem(
    card_id: Uuid,
    on_edit: impl Fn(Uuid) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let app_data = expect_context::<AppDataContext>();

    let card = move || {
        app_data
            .data
            .get()
            .cards
            .iter()
            .find(|card| card.id == card_id)
            .cloned()
    };

    let delete_card = move |_| {
        app_data.update(|data| {
            data.delete_card(card_id);
        });
    };

    view! {
        <Show when=move || card().is_some()>
            {move || {
                let current_card = card().unwrap();
                let interval = if current_card.review_data.repetitions == 0 {
                    "New".to_string()
                } else {
                    format!("{}d", current_card.review_data.interval)
                };
                let is_due = current_card.is_due();
                view! {
                    <div class="bg-white dark:bg-gray-800 rounded-lg shadow p-4 flex items-center gap-4">
                        <div class="flex-1 min-w-0">
                            <p class="text-gray-900 dark:text-white font-medium truncate">
                                {current_card.front.clone()}
                            </p>
                            <p class="text-gray-500 dark:text-gray-400 text-sm truncate">
                                {current_card.back.clone()}
                            </p>
                        </div>

                        <div class="flex items-center gap-2">
                            <span
                                class="px-2 py-1 text-xs rounded-full"
                                class=("bg-orange-100", move || is_due)
                                class=("text-orange-700", move || is_due)
                                class=("dark:bg-orange-900/30", move || is_due)
                                class=("dark:text-orange-400", move || is_due)
                                class=("bg-green-100", move || !is_due)
                                class=("text-green-700", move || !is_due)
                                class=("dark:bg-green-900/30", move || !is_due)
                                class=("dark:text-green-400", move || !is_due)
                            >
                                {interval}
                            </span>

                            <button
                                on:click=move |_| on_edit(card_id)
                                class="p-2 text-gray-500 hover:text-blue-600 dark:text-gray-400 dark:hover:text-blue-400 transition-colors"
                                aria-label="Edit card"
                            >
                                <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        stroke-width="2"
                                        d="M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z"
                                    />
                                </svg>
                            </button>

                            <button
                                on:click=delete_card
                                class="p-2 text-gray-500 hover:text-red-600 dark:text-gray-400 dark:hover:text-red-400 transition-colors"
                                aria-label="Delete card"
                            >
                                <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        stroke-width="2"
                                        d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"
                                    />
                                </svg>
                            </button>
                        </div>
                    </div>
                }
            }}
        </Show>
    }
}
