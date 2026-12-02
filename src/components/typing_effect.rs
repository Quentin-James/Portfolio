use leptos::*;
use std::time::Duration;

/// Indique au terminal si un texte est en train d'être tapé.
#[derive(Clone, Copy)]
pub struct IsTyping(pub RwSignal<bool>);

/// Affiche `input_text` caractère par caractère, avec un curseur clignotant.
#[component]
pub fn TypingEffect(input_text: String) -> impl IntoView {
    let IsTyping(is_typing) = expect_context::<IsTyping>();
    let chars: Vec<char> = input_text.chars().collect();
    let total = chars.len();
    let (count, set_count) = create_signal(0usize);

    is_typing.set(true);

    if let Ok(handle) = set_interval_with_handle(
        move || {
            let current = count.get_untracked();
            if current < total {
                set_count.set(current + 1);
            } else {
                is_typing.set(false);
            }
        },
        Duration::from_millis(35),
    ) {
        on_cleanup(move || handle.clear());
    }

    let typed = move || chars[..count.get()].iter().collect::<String>();
    let done = move || count.get() >= total;

    view! {
        <span class="text-green-400 text-sm leading-relaxed font-mono">
            {typed}
            <Show when=move || !done()>
                <span class="cursor-blink">"|"</span>
            </Show>
        </span>
    }
}
