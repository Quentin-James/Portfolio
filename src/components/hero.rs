use icondata as i;
use leptos::*;
use leptos_icons::*;

use crate::model::User;

const ASCII_LOGO: &str = r"   ____
  / __ \
 | |  | |
 | |  | |
 | |__| |
  \___\_\
";

const COMMANDS: [&str; 13] = [
    "help", "atlas", "neofetch", "about", "projects", "skills", "social", "contact", "whoami",
    "date", "clear", "github", "sudo",
];

/// Ce que produit une commande dans le terminal.
#[derive(Clone)]
enum Output {
    Neofetch,
    About,
    Social,
    Projects,
    Text(String),
}

#[derive(Clone)]
struct Entry {
    command: String,
    output: Output,
}

fn contact_icon(kind: &str) -> i::Icon {
    match kind {
        "github" => i::LuGithub,
        "linkedin" => i::LuLinkedin,
        "gmail" | "email" | "mail" => i::LuMail,
        _ => i::LuGlobe,
    }
}

fn contact_label(kind: &str) -> String {
    match kind {
        "gmail" | "mail" => "email".to_string(),
        other => other.to_string(),
    }
}

#[component]
fn PromptLine(command: String) -> impl IntoView {
    view! {
        <p>
            <span class="text-ok">"➜ "</span>
            <span class="text-accent">"~ "</span>
            <span class="text-fg">{command}</span>
        </p>
    }
}

/// Le bloc « neofetch » : logo ASCII + infos + palette de couleurs.
fn neofetch_view(user: &User) -> View {
    let handle = user.handle();
    let rows = user
        .neofetch
        .iter()
        .map(|info| {
            view! {
                <div class="contents">
                    <span class="text-accent font-bold">{format!("{}:", info.label)}</span>
                    <span class="text-fg">{info.value.clone()}</span>
                </div>
            }
        })
        .collect_view();
    let swatches = [
        "bg-black",
        "bg-red-600",
        "bg-green-600",
        "bg-yellow-600",
        "bg-sky-600",
        "bg-purple-400",
        "bg-teal-600",
        "bg-gray-100",
    ]
    .iter()
    .map(|c| view! { <span class=format!("w-7 h-4 md:w-9 md:h-5 rounded-sm {c}")></span> })
    .collect_view();

    view! {
        <div class="flex flex-col md:flex-row gap-6 md:gap-10 my-4 md:my-6">
            <pre class="text-accent text-sm leading-snug shrink-0 hidden sm:block">{ASCII_LOGO}</pre>
            <div class="flex-grow min-w-0">
                <p class="flex items-center gap-2 md:gap-3 text-lg md:text-2xl font-bold">
                    <Icon icon=i::LuTerminal class="text-accent" width="24" height="24"/>
                    <span>
                        <span class="text-accent">{handle}</span>
                        <span class="text-muted">"@"</span>
                        <span class="text-accent">"portfolio"</span>
                    </span>
                </p>
                <hr class="border-line my-4"/>
                <div class="grid grid-cols-[5.5rem_1fr] md:grid-cols-[10rem_1fr] gap-x-2 gap-y-1 md:gap-y-2 text-[13px] md:text-base">
                    <span class="text-accent font-bold">"Name:"</span>
                    <span class="text-fg">{user.name.clone()}</span>
                    <span class="text-accent font-bold">"Title:"</span>
                    <span class="text-fg">{user.title.clone()}</span>
                    {rows}
                </div>
                <hr class="border-line my-4"/>
                <div class="flex flex-wrap gap-1">{swatches}</div>
            </div>
        </div>
    }
    .into_view()
}

fn social_view(user: &User) -> View {
    view! {
        <div class="flex flex-wrap gap-2 md:gap-3 my-4 md:pl-6">
            {user
                .contacts
                .iter()
                .map(|c| {
                    let label = contact_label(&c.contact_type);
                    view! {
                        <a
                            href=c.link.clone()
                            target="_blank"
                            rel="noopener noreferrer"
                            class="flex items-center gap-2 px-4 py-2 border border-line rounded-md text-fg text-sm hover:border-accent hover:text-accent transition-colors"
                        >
                            <Icon icon=contact_icon(&c.contact_type) width="16" height="16"/>
                            {label}
                        </a>
                    }
                })
                .collect_view()}
        </div>
    }
    .into_view()
}

fn projects_view(user: &User) -> View {
    view! {
        <ul class="my-3 md:pl-6 space-y-1 break-all">
            {user
                .projects
                .iter()
                .map(|p| view! {
                    <li>
                        <span class="text-muted">"drwxr-xr-x  "</span>
                        <a href=p.url.clone() target="_blank" rel="noopener noreferrer" class="text-accent hover:underline">
                            {format!("{}/", p.name)}
                        </a>
                    </li>
                })
                .collect_view()}
        </ul>
    }
    .into_view()
}

fn render_output(user: &User, output: Output) -> View {
    match output {
        Output::Neofetch => neofetch_view(user),
        Output::Social => social_view(user),
        Output::Projects => projects_view(user),
        Output::About => view! {
            <p class="my-3 md:pl-6 text-fg leading-relaxed max-w-3xl">{user.about.clone()}</p>
        }
        .into_view(),
        Output::Text(text) => view! {
            <p class="my-2 md:pl-6 text-muted whitespace-pre-wrap">{text}</p>
        }
        .into_view(),
    }
}

fn run_command(user: &User, raw: &str) -> Option<Output> {
    let cmd = raw.trim().to_lowercase();
    let out = match cmd.as_str() {
        "help" | "?" => Output::Text(
            "available commands:\n  neofetch  about  projects  atlas  skills  social  contact\n  whoami  date  github  clear"
                .to_string(),
        ),
        "neofetch" => Output::Neofetch,
        "about" | "cat about.txt" => Output::About,
        "social" | "ls" | "ls -la" | "ls -la ./social" => Output::Social,
        "projects" | "ls ./projects" => Output::Projects,
        "skills" => {
            let names: Vec<String> = user.skills.iter().map(|s| s.title.clone()).collect();
            Output::Text(if names.is_empty() { "coming soon...".into() } else { names.join(" · ") })
        }
        "contact" => {
            let mail = user
                .contacts
                .iter()
                .find(|c| c.link.starts_with("mailto:"))
                .map(|c| c.link.trim_start_matches("mailto:").to_string());
            Output::Text(match mail {
                Some(m) => format!("mail me at {m}"),
                None => "see ./social".into(),
            })
        }
        "whoami" => Output::Text(user.name.clone()),
        "atlas" | "./atlas" => Output::Text(
            "atlas: still compiling... something big is coming. Stay tuned 👀".into(),
        ),
        "date" => Output::Text(js_sys::Date::new_0().to_string().into()),
        "github" => Output::Text(
            user.contacts
                .iter()
                .find(|c| c.contact_type == "github")
                .map(|c| c.link.clone())
                .unwrap_or_else(|| "no github link".into()),
        ),
        _ if cmd.starts_with("sudo") => Output::Text("nice try 😏".into()),
        "" => return None,
        _ => Output::Text(format!("command not found: {cmd}. Type 'help'.")),
    };
    Some(out)
}

#[component]
pub fn Hero(user: User) -> impl IntoView {
    let user = store_value(user);
    let handle = user.with_value(|u| u.handle());

    let history = create_rw_signal(vec![
        Entry {
            command: "neofetch".into(),
            output: Output::Neofetch,
        },
        Entry {
            command: "cat about.txt".into(),
            output: Output::About,
        },
        Entry {
            command: "ls -la ./social".into(),
            output: Output::Social,
        },
    ]);
    let typed = create_rw_signal(Vec::<String>::new());
    let cursor = create_rw_signal(None::<usize>);
    let input = create_rw_signal(String::new());
    let input_ref = create_node_ref::<html::Input>();
    let body_ref = create_node_ref::<html::Div>();

    // Garde la dernière sortie visible.
    create_effect(move |first: Option<()>| {
        history.track();
        if first.is_some() {
            if let Some(el) = body_ref.get() {
                el.set_scroll_top(el.scroll_height());
            }
        }
    });

    let submit = move || {
        let cmd = input.get_untracked();
        input.set(String::new());
        cursor.set(None);
        if !cmd.trim().is_empty() {
            typed.update(|t| t.push(cmd.clone()));
        }
        if cmd.trim().eq_ignore_ascii_case("clear") {
            history.set(Vec::new());
            return;
        }
        if let Some(output) = user.with_value(|u| run_command(u, &cmd)) {
            history.update(|h| {
                h.push(Entry {
                    command: cmd,
                    output,
                })
            });
        }
    };

    let on_keydown = move |ev: ev::KeyboardEvent| match ev.key().as_str() {
        "Enter" => submit(),
        "ArrowUp" => {
            ev.prevent_default();
            let t = typed.get_untracked();
            if t.is_empty() {
                return;
            }
            let idx = match cursor.get_untracked() {
                None => t.len() - 1,
                Some(0) => 0,
                Some(n) => n - 1,
            };
            cursor.set(Some(idx));
            input.set(t[idx].clone());
        }
        "ArrowDown" => {
            ev.prevent_default();
            let t = typed.get_untracked();
            match cursor.get_untracked() {
                Some(n) if n + 1 < t.len() => {
                    cursor.set(Some(n + 1));
                    input.set(t[n + 1].clone());
                }
                _ => {
                    cursor.set(None);
                    input.set(String::new());
                }
            }
        }
        "Tab" => {
            ev.prevent_default();
            let current = input.get_untracked().to_lowercase();
            if current.is_empty() {
                return;
            }
            if let Some(c) = COMMANDS.iter().find(|c| c.starts_with(&current)) {
                input.set(c.to_string());
            }
        }
        _ => {}
    };

    let title = format!("{handle}@portfolio: ~");

    view! {
        <section id="about" class="scroll-mt-20 px-3 md:px-4 pt-6 md:pt-10 pb-6">
            <div class="max-w-5xl mx-auto border border-line bg-panel rounded-lg shadow-2xl font-mono">
                <div class="relative flex items-center px-4 md:px-5 py-3 border-b border-line">
                    <div class="flex gap-1.5 md:gap-2">
                        <span class="w-3 h-3 md:w-3.5 md:h-3.5 rounded-full bg-red-600"></span>
                        <span class="w-3 h-3 md:w-3.5 md:h-3.5 rounded-full bg-yellow-500"></span>
                        <span class="w-3 h-3 md:w-3.5 md:h-3.5 rounded-full bg-green-600"></span>
                    </div>
                    <span class="absolute left-1/2 -translate-x-1/2 flex items-center gap-2 text-xs md:text-sm text-muted whitespace-nowrap">
                        <Icon icon=i::LuTerminal class="text-accent" width="14" height="14"/>
                        {title}
                    </span>
                </div>

                <div
                    node_ref=body_ref
                    class="p-4 md:p-10 md:max-h-[75vh] md:overflow-y-auto cursor-text text-[13px] md:text-base"
                    on:click=move |_| {
                        if let Some(el) = input_ref.get() {
                            let _ = el.focus();
                        }
                    }
                >
                    <For
                        each=move || history.get().into_iter().enumerate()
                        key=|(idx, e)| (*idx, e.command.clone())
                        children=move |(idx, e)| {
                            let separator = idx > 0;
                            view! {
                                <div class:mt-5=separator class:pt-5=separator class:border-t=separator class="border-line">
                                    <PromptLine command=e.command.clone()/>
                                    {user.with_value(|u| render_output(u, e.output.clone()))}
                                </div>
                            }
                        }
                    />

                    <div class="flex items-center mt-6 md:mt-8 text-base">
                        <span class="text-ok mr-2">"➜"</span>
                        <span class="text-accent">"~"</span>
                        <input
                            node_ref=input_ref
                            type="text"
                            aria-label="Terminal"
                            autocomplete="off"
                            spellcheck="false"
                            placeholder="Type 'help'..."
                            prop:value=move || input.get()
                            on:input=move |ev| input.set(event_target_value(&ev))
                            on:keydown=on_keydown
                            class="flex-grow min-w-0 ml-2 text-base bg-transparent text-fg placeholder:text-muted focus:outline-none"
                            style="caret-color: var(--green);"
                        />
                    </div>
                </div>
            </div>

            <div class="flex flex-col items-center gap-4 mt-6 md:mt-10">
                <a
                    href="#projects"
                    class="flex items-center gap-3 px-6 py-3 md:px-8 md:py-4 bg-accent text-white font-mono font-bold hover:opacity-90 transition-opacity"
                >
                    <Icon icon=i::LuTerminal width="20" height="20"/>
                    "Explorer le portfolio"
                </a>
                <p class="font-mono text-sm text-muted text-center hidden md:block">
                    "💡 Try "
                    <span class="text-accent">"neofetch"</span>
                    " or "
                    <span class="text-accent">"help"</span>
                    " • Use ↑/↓ for history • Tab for autocomplete"
                </p>
                <p class="font-mono text-xs text-muted text-center md:hidden">
                    "💡 Tap the terminal and type "
                    <span class="text-accent">"help"</span>
                </p>
            </div>
        </section>
    }
}
