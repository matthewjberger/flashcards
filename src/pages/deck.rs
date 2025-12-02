use crate::components::card_editor::{CardListItem, CreateCardModal, EditCardModal};
use crate::components::deck_editor::EditDeckModal;
use crate::components::statistics::DeckStatistics;
use crate::AppDataContext;
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use uuid::Uuid;

#[component]
pub fn DeckPage() -> impl IntoView {
    let params = use_params_map();
    let app_data = expect_context::<AppDataContext>();

    let deck_id = move || {
        params
            .read()
            .get("id")
            .and_then(|id| Uuid::parse_str(&id).ok())
    };

    let deck = move || {
        deck_id().and_then(|id| {
            app_data
                .data
                .get()
                .decks
                .iter()
                .find(|deck| deck.id == id)
                .cloned()
        })
    };

    let cards = move || {
        deck_id()
            .map(|id| {
                app_data
                    .data
                    .get()
                    .cards
                    .iter()
                    .filter(|card| card.deck_id == id)
                    .cloned()
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };

    let (show_add_card_modal, set_show_add_card_modal) = signal(false);
    let (show_edit_deck_modal, set_show_edit_deck_modal) = signal(false);
    let (editing_card_id, set_editing_card_id) = signal(None::<Uuid>);

    let study_url = move || deck_id().map(|id| format!("/study/{}", id)).unwrap_or_default();
    let stats = move || {
        deck_id()
            .map(|id| app_data.data.get().deck_stats(id))
            .unwrap_or_default()
    };

    view! {
        <Show
            when=move || deck().is_some()
            fallback=|| {
                view! {
                    <div class="text-center py-16">
                        <h2 class="text-xl font-bold text-gray-900 dark:text-white mb-2">
                            "Deck not found"
                        </h2>
                        <a
                            href="/"
                            class="text-blue-600 dark:text-blue-400 hover:underline"
                        >
                            "Back to decks"
                        </a>
                    </div>
                }
            }
        >
            {move || {
                let current_deck = deck().unwrap();
                let current_deck_id = current_deck.id;
                view! {
                    <div>
                        <div class="flex items-center gap-2 text-sm text-gray-500 dark:text-gray-400 mb-4">
                            <a href="/" class="hover:text-blue-600 dark:hover:text-blue-400">
                                "Decks"
                            </a>
                            <span>"/"</span>
                            <span class="text-gray-900 dark:text-white">
                                {current_deck.name.clone()}
                            </span>
                        </div>

                        <div class="flex flex-col md:flex-row md:items-start justify-between gap-4 mb-8">
                            <div>
                                <h1 class="text-3xl font-bold text-gray-900 dark:text-white">
                                    {current_deck.name.clone()}
                                </h1>
                                <p class="text-gray-600 dark:text-gray-400 mt-1">
                                    {current_deck.description.clone()}
                                </p>
                            </div>

                            <div class="flex gap-2">
                                <button
                                    on:click=move |_| set_show_edit_deck_modal.set(true)
                                    class="px-4 py-2 bg-gray-100 dark:bg-gray-700 hover:bg-gray-200 dark:hover:bg-gray-600 text-gray-900 dark:text-white rounded-lg transition-colors font-medium"
                                >
                                    "Edit Deck"
                                </button>
                                <a
                                    href=study_url()
                                    class="px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg transition-colors font-medium flex items-center gap-2"
                                    class=("opacity-50", move || stats().due == 0)
                                    class=("pointer-events-none", move || stats().due == 0)
                                >
                                    <svg
                                        class="w-5 h-5"
                                        fill="none"
                                        stroke="currentColor"
                                        viewBox="0 0 24 24"
                                    >
                                        <path
                                            stroke-linecap="round"
                                            stroke-linejoin="round"
                                            stroke-width="2"
                                            d="M14.752 11.168l-3.197-2.132A1 1 0 0010 9.87v4.263a1 1 0 001.555.832l3.197-2.132a1 1 0 000-1.664z"
                                        />
                                        <path
                                            stroke-linecap="round"
                                            stroke-linejoin="round"
                                            stroke-width="2"
                                            d="M21 12a9 9 0 11-18 0 9 9 0 0118 0z"
                                        />
                                    </svg>
                                    {move || format!("Study ({} due)", stats().due)}
                                </a>
                            </div>
                        </div>

                        <div class="mb-8">
                            <DeckStatistics deck_id=current_deck_id/>
                        </div>

                        <div class="mb-6 flex items-center justify-between">
                            <h2 class="text-xl font-bold text-gray-900 dark:text-white">"Cards"</h2>
                            <button
                                on:click=move |_| set_show_add_card_modal.set(true)
                                class="px-4 py-2 bg-green-600 hover:bg-green-700 text-white rounded-lg transition-colors font-medium flex items-center gap-2"
                            >
                                <svg
                                    class="w-5 h-5"
                                    fill="none"
                                    stroke="currentColor"
                                    viewBox="0 0 24 24"
                                >
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        stroke-width="2"
                                        d="M12 4v16m8-8H4"
                                    />
                                </svg>
                                "Add Card"
                            </button>
                        </div>

                        <Show
                            when=move || !cards().is_empty()
                            fallback=|| {
                                view! {
                                    <div class="text-center py-12 bg-gray-50 dark:bg-gray-800/50 rounded-xl">
                                        <p class="text-gray-500 dark:text-gray-400">
                                            "No cards in this deck yet. Add some cards to start studying!"
                                        </p>
                                    </div>
                                }
                            }
                        >
                            <div class="space-y-3">
                                <For
                                    each=cards
                                    key=|card| card.id
                                    children=move |card| {
                                        view! {
                                            <CardListItem
                                                card_id=card.id
                                                on_edit=move |id| set_editing_card_id.set(Some(id))
                                            />
                                        }
                                    }
                                />
                            </div>
                        </Show>

                        <CreateCardModal
                            deck_id=current_deck_id
                            show=show_add_card_modal
                            on_close=move || set_show_add_card_modal.set(false)
                        />

                        <EditDeckModal
                            deck_id=current_deck_id
                            show=show_edit_deck_modal
                            on_close=move || set_show_edit_deck_modal.set(false)
                        />

                        {move || {
                            editing_card_id.get().map(|card_id| {
                                let (show_edit, _) = signal(true);
                                view! {
                                    <EditCardModal
                                        card_id=card_id
                                        show=show_edit
                                        on_close=move || set_editing_card_id.set(None)
                                    />
                                }
                            })
                        }}
                    </div>
                }
            }}
        </Show>
    }
}
