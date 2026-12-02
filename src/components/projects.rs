use icondata as i;
use leptos::*;
use leptos_icons::*;

use crate::components::section::Section;
use crate::model::Project;

#[component]
pub fn Projects(projects: Vec<Project>) -> impl IntoView {
    view! {
        <Section id="projects" title="projects" command="ls -la ./projects">
            <div class="grid grid-cols-1 md:grid-cols-2 gap-4 font-mono">
                {projects
                    .into_iter()
                    .map(|p| view! {
                        <a
                            href=p.url
                            target="_blank"
                            rel="noopener noreferrer"
                            class="group flex flex-col p-4 md:p-5 border border-line rounded-md bg-bg hover:border-accent transition-colors"
                        >
                            <div class="flex items-center justify-between mb-3">
                                <span class="flex items-center gap-2 text-accent font-bold break-all">
                                    <Icon icon=i::LuFolderOpen width="16" height="16"/>
                                    {p.name}
                                </span>
                                <Icon icon=i::LuGithub class="text-muted group-hover:text-accent shrink-0" width="18" height="18"/>
                            </div>
                            <p class="text-sm text-muted mb-4 flex-grow">{p.description}</p>
                            <div class="flex flex-wrap gap-2">
                                {p.tags
                                    .into_iter()
                                    .map(|t| view! {
                                        <span class="text-xs px-2 py-1 border border-line rounded text-ok">{t}</span>
                                    })
                                    .collect_view()}
                            </div>
                        </a>
                    })
                    .collect_view()}
            </div>
        </Section>
    }
}
