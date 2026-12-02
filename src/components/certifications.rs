use leptos::*;

use crate::components::section::Section;
use crate::model::Certification;

#[component]
pub fn Certifications(certs: Vec<Certification>) -> impl IntoView {
    view! {
        <Section id="certifications" title="certs" command="ls ./certs">
            <div class="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-4 font-mono">
                {certs
                    .into_iter()
                    .map(|c| view! {
                        <a
                            href=c.link
                            target="_blank"
                            rel="noopener noreferrer"
                            class="flex flex-col items-center gap-3 p-4 md:p-5 border border-line rounded-md bg-bg hover:border-accent transition-colors text-center"
                        >
                            <img src=c.badge alt=format!("Badge {}", c.title) class="w-28 h-28 object-contain"/>
                            <span class="text-accent font-bold text-sm">{c.title}</span>
                            <span class="text-muted text-xs">{format!("{} · {}", c.provider, c.date)}</span>
                        </a>
                    })
                    .collect_view()}
            </div>
        </Section>
    }
}
