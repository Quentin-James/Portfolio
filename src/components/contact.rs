use icondata as i;
use leptos::*;
use leptos_icons::*;

use crate::components::section::Section;
use crate::model::Contact as ContactData;

fn contact_icon(kind: &str) -> i::Icon {
    match kind {
        "github" => i::LuGithub,
        "linkedin" => i::LuLinkedin,
        "gmail" | "email" | "mail" => i::LuMail,
        _ => i::LuGlobe,
    }
}

#[component]
pub fn Contact(contacts: Vec<ContactData>) -> impl IntoView {
    view! {
        <Section id="contact" title="contact" command="./contact.sh">
            <div class="font-mono">
                <p class="text-muted mb-6">"Un projet, une question ou juste envie d'échanger ? Écris-moi."</p>
                <div class="flex flex-wrap gap-3">
                    {contacts
                        .into_iter()
                        .map(|c| {
                            let icon = contact_icon(&c.contact_type);
                            let label = if c.link.starts_with("mailto:") {
                                c.link.trim_start_matches("mailto:").to_string()
                            } else {
                                c.contact_type.clone()
                            };
                            view! {
                                <a
                                    href=c.link
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    class="flex items-center gap-2 px-4 py-2 border border-line rounded-md text-fg text-sm hover:border-accent hover:text-accent transition-colors"
                                >
                                    <Icon icon=icon width="16" height="16"/>
                                    {label}
                                </a>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </Section>
    }
}
