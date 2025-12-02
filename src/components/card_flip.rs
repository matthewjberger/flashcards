use crate::models::Card;
use leptos::prelude::*;

#[component]
pub fn FlipCard(
    card: Card,
    is_flipped: ReadSignal<bool>,
    on_flip: impl Fn() + Copy + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <div class="perspective-1000 w-full max-w-2xl mx-auto" style="height: 300px;">
            <div
                class="relative w-full h-full cursor-pointer transition-transform duration-500 transform-style-3d"
                class=("rotate-y-180", move || is_flipped.get())
                on:click=move |_| on_flip()
            >
                <div class="absolute inset-0 w-full h-full backface-hidden">
                    <div class="w-full h-full bg-white dark:bg-gray-800 rounded-2xl shadow-xl flex flex-col items-center justify-center p-8 border-2 border-gray-200 dark:border-gray-700">
                        <p class="text-sm text-gray-500 dark:text-gray-400 uppercase tracking-wider mb-4">
                            "Question"
                        </p>
                        <p class="text-xl md:text-2xl text-center text-gray-900 dark:text-white font-medium">
                            {card.front.clone()}
                        </p>
                        <p class="text-sm text-gray-400 dark:text-gray-500 mt-8">
                            "Click to reveal answer"
                        </p>
                    </div>
                </div>

                <div class="absolute inset-0 w-full h-full backface-hidden rotate-y-180">
                    <div class="w-full h-full bg-gradient-to-br from-blue-500 to-blue-600 dark:from-blue-600 dark:to-blue-700 rounded-2xl shadow-xl flex flex-col items-center justify-center p-8">
                        <p class="text-sm text-blue-100 uppercase tracking-wider mb-4">"Answer"</p>
                        <p class="text-xl md:text-2xl text-center text-white font-medium">
                            {card.back.clone()}
                        </p>
                    </div>
                </div>
            </div>
        </div>
    }
}
