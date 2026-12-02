use leptos::*;

use crate::components::typing_effect::{IsTyping, TypingEffect};
use crate::model::User;

#[derive(Clone)]
struct Entry {
    command: String,
    result: String,
}

/// Faux terminal : tape le texte « à propos », puis accepte des commandes.
#[component]
pub fn Terminal(user: User, show_intro: bool, show_term: RwSignal<bool>) -> impl IntoView {
    let is_typing = create_rw_signal(show_intro);
    provide_context(IsTyping(is_typing));

    let history = create_rw_signal(Vec::<Entry>::new());
    let input = create_rw_signal(String::new());
    let input_ref = create_node_ref::<html::Input>();
    let box_ref = create_node_ref::<html::Div>();

    // Prénom en minuscules pour l'invite : « quentin@command-center »
    let host = user
        .name
        .split_whitespace()
        .next()
        .unwrap_or("me")
        .to_lowercase();

    let run = {
        let user = user.clone();
        move |cmd: String| {
            let lower = cmd.trim().to_lowercase();
            let result = match lower.as_str() {
                "help" | "?" | "h" => {
                    "try: whoami, about, projects, skills, contact, cert, clear, exit".to_string()
                }
                "hi" | "hello" | "salut" | "bonjour" => "Hey there! :)".to_string(),
                "whoami" => "guest".to_string(),
                "about" => user.about.clone(),
                "projects" | "exp" => {
                    let names: Vec<String> = user.projects.iter().map(|p| p.name.clone()).collect();
                    if names.is_empty() {
                        "Coming soon...".to_string()
                    } else {
                        names.join(", ")
                    }
                }
                "skills" => {
                    let names: Vec<String> = user.skills.iter().map(|s| s.title.clone()).collect();
                    if names.is_empty() {
                        "I can juggle with bits and bytes!".to_string()
                    } else {
                        names.join(", ")
                    }
                }
                "contact" => {
                    let mail = user
                        .contacts
                        .iter()
                        .find(|c| c.link.starts_with("mailto:"))
                        .map(|c| c.link.trim_start_matches("mailto:").to_string());
                    match mail {
                        Some(m) => format!("Send a pigeon to the nearest tree or mail me at {m}"),
                        None => "Scroll down to the contact section!".to_string(),
                    }
                }
                "cert" => {
                    if user.certifications.is_empty() {
                        "Certified Binary Whisperer!!".to_string()
                    } else {
                        user.certifications
                            .iter()
                            .map(|c| c.title.clone())
                            .collect::<Vec<_>>()
                            .join(", ")
                    }
                }
                "clear" => {
                    history.set(Vec::new());
                    input.set(String::new());
                    return;
                }
                "exit" => {
                    history.set(Vec::new());
                    input.set(String::new());
                    show_term.set(false);
                    return;
                }
                "" => return,
                _ => "Invalid Command! Try 'help or h or ?'".to_string(),
            };
            history.update(|h| h.push(Entry { command: cmd, result }));
            input.set(String::new());
        }
    };

    // Après chaque commande : redonne le focus au champ et descend en bas.
    create_effect(move |_| {
        history.track();
        let typing = is_typing.get();
        if let Some(el) = box_ref.get() {
            el.set_scroll_top(el.scroll_height());
        }
        if !typing {
            if let Some(el) = input_ref.get() {
                let _ = el.focus();
            }
        }
    });

    let prompt_host = host.clone();
    let render_history = move || {
        let entries = history.get();
        let last = entries.len().saturating_sub(1);
        entries
            .into_iter()
            .enumerate()
            .map(|(idx, e)| {
                view! {
                    <div>
                        <div class="text-sm leading-relaxed font-mono">
                            <span class="text-yellow-400">"guest@command-center"</span>
                            <span class="text-yellow-500">":-$ "</span>
                            <span class="text-green-400">{e.command}</span>
                        </div>
                        <div class="text-sm leading-relaxed font-mono">
                            {if idx == last {
                                view! { <TypingEffect input_text=e.result/> }.into_view()
                            } else {
                                view! { <span class="text-green-400">{e.result}</span> }.into_view()
                            }}
                        </div>
                    </div>
                }
            })
            .collect_view()
    };

    let about = user.about.clone();

    view! {
        <div
            node_ref=box_ref
            class="bg-black p-6 rounded-md shadow-lg overflow-y-auto flex flex-col h-96 cursor-text"
            on:click=move |_| {
                if let Some(el) = input_ref.get() {
                    let _ = el.focus();
                }
            }
        >
            <div class="relative flex-grow">
                {show_intro.then(|| view! {
                    <span class="text-sm leading-relaxed font-mono">
                        <span class="text-red-400">{format!("{prompt_host}@command-center")}</span>
                        <span class="text-red-500">":/# "</span>
                    </span>
                    <TypingEffect input_text=about.clone()/>
                })}
                {render_history}
                <Show when=move || !is_typing.get()>
                    <div class="flex w-full">
                        <span class="text-sm leading-relaxed font-mono whitespace-nowrap">
                            <span class="text-yellow-400">"guest@command-center"</span>
                            <span class="text-yellow-500">":-$ "</span>
                        </span>
                        <div class="flex-grow relative pl-2">
                            <input
                                node_ref=input_ref
                                type="text"
                                aria-label="Terminal"
                                prop:value=move || input.get()
                                on:input=move |ev| input.set(event_target_value(&ev))
                                on:keydown={
                                    let run = run.clone();
                                    move |ev| {
                                        if ev.key() == "Enter" {
                                            run(input.get_untracked());
                                        }
                                    }
                                }
                                class="block bg-transparent text-green-500 font-mono focus:outline-none w-full truncate"
                                style="caret-color: green;"
                            />
                        </div>
                    </div>
                </Show>
            </div>
        </div>
    }
}
