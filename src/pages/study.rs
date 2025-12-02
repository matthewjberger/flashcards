use crate::components::study_session::StudySession;
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use uuid::Uuid;

#[component]
pub fn StudyPage() -> impl IntoView {
    let params = use_params_map();

    let deck_id = move || {
        params
            .read()
            .get("id")
            .and_then(|id| Uuid::parse_str(&id).ok())
    };

    view! {
        <Show
            when=move || deck_id().is_some()
            fallback=|| {
                view! {
                    <div class="text-center py-16">
                        <h2 class="text-xl font-bold text-gray-900 dark:text-white mb-2">
                            "Deck not found"
                        </h2>
                        <a href="/" class="text-blue-600 dark:text-blue-400 hover:underline">
                            "Back to decks"
                        </a>
                    </div>
                }
            }
        >
            {move || {
                let id = deck_id().unwrap();
                view! { <StudySession deck_id=id/> }
            }}
        </Show>
    }
}
