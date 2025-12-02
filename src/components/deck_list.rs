use crate::AppDataContext;
use leptos::prelude::*;
use uuid::Uuid;

#[component]
pub fn DeckList() -> impl IntoView {
    let app_data = expect_context::<AppDataContext>();

    let decks = move || app_data.data.get().decks.clone();

    view! {
        <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
            <For
                each=decks
                key=|deck| deck.id
                children=move |deck| {
                    view! { <DeckCard deck_id=deck.id/> }
                }
            />
        </div>
    }
}

#[component]
fn DeckCard(deck_id: Uuid) -> impl IntoView {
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

    let stats = move || app_data.data.get().deck_stats(deck_id);

    let delete_deck = move |_| {
        app_data.update(|data| {
            data.delete_deck(deck_id);
        });
    };

    view! {
        <Show when=move || deck().is_some()>
            {move || {
                let current_deck = deck().unwrap();
                let current_stats = stats();
                let deck_url = format!("/deck/{}", deck_id);
                let study_url = format!("/study/{}", deck_id);
                view! {
                    <div class="bg-white dark:bg-gray-800 rounded-xl shadow-lg hover:shadow-xl transition-shadow p-6 flex flex-col">
                        <div class="flex-1">
                            <h3 class="text-xl font-bold text-gray-900 dark:text-white mb-2">
                                {current_deck.name.clone()}
                            </h3>
                            <p class="text-gray-600 dark:text-gray-400 text-sm mb-4 line-clamp-2">
                                {current_deck.description.clone()}
                            </p>

                            <div class="grid grid-cols-3 gap-2 mb-4">
                                <div class="text-center p-2 bg-blue-50 dark:bg-blue-900/20 rounded-lg">
                                    <div class="text-lg font-bold text-blue-600 dark:text-blue-400">
                                        {current_stats.total}
                                    </div>
                                    <div class="text-xs text-gray-600 dark:text-gray-400">"Total"</div>
                                </div>
                                <div class="text-center p-2 bg-orange-50 dark:bg-orange-900/20 rounded-lg">
                                    <div class="text-lg font-bold text-orange-600 dark:text-orange-400">
                                        {current_stats.due}
                                    </div>
                                    <div class="text-xs text-gray-600 dark:text-gray-400">"Due"</div>
                                </div>
                                <div class="text-center p-2 bg-green-50 dark:bg-green-900/20 rounded-lg">
                                    <div class="text-lg font-bold text-green-600 dark:text-green-400">
                                        {current_stats.new}
                                    </div>
                                    <div class="text-xs text-gray-600 dark:text-gray-400">"New"</div>
                                </div>
                            </div>
                        </div>

                        <div class="flex gap-2 mt-auto">
                            <a
                                href=study_url
                                class="flex-1 py-2 px-4 bg-blue-600 hover:bg-blue-700 text-white text-center rounded-lg transition-colors font-medium"
                            >
                                "Study"
                            </a>
                            <a
                                href=deck_url
                                class="flex-1 py-2 px-4 bg-gray-100 dark:bg-gray-700 hover:bg-gray-200 dark:hover:bg-gray-600 text-gray-900 dark:text-white text-center rounded-lg transition-colors font-medium"
                            >
                                "Edit"
                            </a>
                            <button
                                on:click=delete_deck
                                class="py-2 px-3 bg-red-100 dark:bg-red-900/30 hover:bg-red-200 dark:hover:bg-red-900/50 text-red-600 dark:text-red-400 rounded-lg transition-colors"
                                aria-label="Delete deck"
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
