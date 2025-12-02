use crate::models::Deck;
use crate::AppDataContext;
use chrono::Utc;
use leptos::prelude::*;
use uuid::Uuid;

#[component]
pub fn CreateDeckModal(
    show: ReadSignal<bool>,
    on_close: impl Fn() + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let app_data = expect_context::<AppDataContext>();
    let (name, set_name) = signal(String::new());
    let (description, set_description) = signal(String::new());

    let create_deck = move |_| {
        let deck_name = name.get();
        if deck_name.is_empty() {
            return;
        }

        let deck = Deck::new(deck_name, description.get());
        app_data.update(|data| {
            data.add_deck(deck);
        });

        set_name.set(String::new());
        set_description.set(String::new());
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
                    class="bg-white dark:bg-gray-800 rounded-xl shadow-2xl p-6 w-full max-w-md mx-4"
                    on:click=|event| event.stop_propagation()
                >
                    <h2 class="text-2xl font-bold text-gray-900 dark:text-white mb-6">
                        "Create New Deck"
                    </h2>

                    <div class="space-y-4">
                        <div>
                            <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                                "Deck Name"
                            </label>
                            <input
                                type="text"
                                prop:value=move || name.get()
                                on:input=move |event| set_name.set(event_target_value(&event))
                                placeholder="Enter deck name..."
                                class="w-full px-4 py-2 rounded-lg border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                            />
                        </div>

                        <div>
                            <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                                "Description"
                            </label>
                            <textarea
                                prop:value=move || description.get()
                                on:input=move |event| set_description.set(event_target_value(&event))
                                placeholder="Enter deck description..."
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
                            on:click=create_deck
                            disabled=move || name.get().is_empty()
                            class="flex-1 py-2 px-4 bg-blue-600 hover:bg-blue-700 disabled:bg-blue-400 disabled:cursor-not-allowed text-white rounded-lg transition-colors font-medium"
                        >
                            "Create"
                        </button>
                    </div>
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn EditDeckModal(
    deck_id: Uuid,
    show: ReadSignal<bool>,
    on_close: impl Fn() + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let app_data = expect_context::<AppDataContext>();

    let deck = move || {
        app_data
            .data
            .get()
            .decks
            .iter()
            .find(|deck| deck.id == deck_id)
            .cloned()
    };

    let (name, set_name) = signal(String::new());
    let (description, set_description) = signal(String::new());

    Effect::new(move || {
        if show.get() {
            if let Some(current_deck) = deck() {
                set_name.set(current_deck.name.clone());
                set_description.set(current_deck.description.clone());
            }
        }
    });

    let save_deck = move |_| {
        let deck_name = name.get();
        if deck_name.is_empty() {
            return;
        }

        app_data.update(|data| {
            if let Some(deck) = data.get_deck_mut(deck_id) {
                deck.name = deck_name;
                deck.description = description.get();
                deck.updated_at = Utc::now();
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
                    class="bg-white dark:bg-gray-800 rounded-xl shadow-2xl p-6 w-full max-w-md mx-4"
                    on:click=|event| event.stop_propagation()
                >
                    <h2 class="text-2xl font-bold text-gray-900 dark:text-white mb-6">
                        "Edit Deck"
                    </h2>

                    <div class="space-y-4">
                        <div>
                            <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                                "Deck Name"
                            </label>
                            <input
                                type="text"
                                prop:value=move || name.get()
                                on:input=move |event| set_name.set(event_target_value(&event))
                                class="w-full px-4 py-2 rounded-lg border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-gray-900 dark:text-white focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                            />
                        </div>

                        <div>
                            <label class="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                                "Description"
                            </label>
                            <textarea
                                prop:value=move || description.get()
                                on:input=move |event| set_description.set(event_target_value(&event))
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
                            on:click=save_deck
                            disabled=move || name.get().is_empty()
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
