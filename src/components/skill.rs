use icondata as i;
use leptos::*;
use leptos_icons::*;

use crate::components::section::Section;
use crate::model::Skill as SkillData;

/// Icône et couleur d'une compétence, d'après son nom (champ "title" du JSON).
fn skill_icon(title: &str) -> (i::Icon, &'static str) {
    match title.to_lowercase().as_str() {
        "rust" => (i::SiRust, "text-[#DEA584]"),
        "c#" | "csharp" => (i::TbBrandCSharp, "text-[#9B4F96]"),
        ".net" | "dotnet" => (i::SiDotnet, "text-[#512BD4]"),
        "angular" => (i::SiAngular, "text-[#DD0031]"),
        "typescript" => (i::SiTypescript, "text-[#3178C6]"),
        "javascript" => (i::SiJavascript, "text-[#F7DF1E]"),
        "python" => (i::BiPython, "text-[#3776AB]"),
        "go" => (i::SiGo, "text-[#00ADD8]"),
        "java" => (i::SiOpenjdk, "text-[#E32636]"),
        "c/c++" | "c++" => (i::BiCPlusPlus, "text-yellow-500"),
        "html" | "html / css" | "html/css" => (i::SiHtml5, "text-[#E34F26]"),
        "vue" | "vue.js" => (i::SiVuedotjs, "text-[#4FC08D]"),
        "fastapi" => (i::SiFastapi, "text-[#009688]"),
        "django" => (i::SiDjango, "text-[#44B78B]"),
        "php" => (i::SiPhp, "text-[#777BB4]"),
        "symfony" => (i::SiSymfony, "text-fg"),
        "ionic" => (i::SiIonic, "text-[#3880FF]"),
        "three.js" => (i::SiThreedotjs, "text-fg"),
        "mongodb" => (i::SiMongodb, "text-[#47A248]"),
        "azure devops" => (i::SiAzuredevops, "text-[#0078D7]"),
        "entity framework" | "ef core" => (i::SiDotnet, "text-[#512BD4]"),
        "mistral ai" | "llm" => (i::LuBrainCircuit, "text-[#FA520F]"),
        "sass" | "scss" => (i::SiSass, "text-[#CC6699]"),
        "css" => (i::SiCss3, "text-[#1572B6]"),
        "tailwind" => (i::SiTailwindcss, "text-[#06B6D4]"),
        "react" => (i::SiReact, "text-[#61DAFB]"),
        "node.js" | "nodejs" => (i::SiNodedotjs, "text-[#5FA04E]"),
        "webassembly" | "wasm" => (i::SiWebassembly, "text-[#654FF0]"),
        "ai" | "ia" | "machine learning" => (i::LuBrainCircuit, "text-[#FF6F61]"),
        "openai" => (i::SiOpenai, "text-fg"),
        "pytorch" => (i::SiPytorch, "text-[#EE4C2C]"),
        "tensorflow" => (i::SiTensorflow, "text-[#FF6F00]"),
        "docker" => (i::SiDocker, "text-[#2496ED]"),
        "git" => (i::SiGit, "text-[#F05032]"),
        "linux" => (i::SiLinux, "text-fg"),
        "windows" => (i::SiWindows, "text-[#0078D7]"),
        "macos" => (i::SiApple, "text-[#A1A1A1]"),
        "sql server" => (i::SiMicrosoftsqlserver, "text-[#CC2927]"),
        "mysql" => (i::SiMysql, "text-[#4479A1]"),
        "postgresql" => (i::SiPostgresql, "text-[#336791]"),
        _ => (i::BsTerminal, "text-[#89E051]"),
    }
}

#[component]
pub fn Skill(skills: Vec<SkillData>) -> impl IntoView {
    // Les catégories viennent du JSON, dans l'ordre où elles apparaissent.
    let mut categories: Vec<String> = Vec::new();
    for s in &skills {
        if !categories.contains(&s.category) {
            categories.push(s.category.clone());
        }
    }
    let active = create_rw_signal(categories.first().cloned().unwrap_or_default());

    let tabs = categories
        .into_iter()
        .map(|cat| {
            let is_active = {
                let cat = cat.clone();
                move || active.get() == cat
            };
            let label = cat.clone();
            view! {
                <button
                    class="px-3 py-1.5 md:px-4 md:py-2 border rounded-md text-xs md:text-sm transition-colors"
                    class=("border-accent", is_active.clone())
                    class=("text-accent", is_active.clone())
                    class=("border-line", { let f = is_active.clone(); move || !f() })
                    class=("text-muted", move || !is_active())
                    on:click=move |_| active.set(cat.clone())
                >
                    {format!("./{label}")}
                </button>
            }
        })
        .collect_view();

    let rows = move || {
        skills
            .iter()
            .filter(|s| s.category == active.get())
            .map(|s| {
                let (icon, default_color) = skill_icon(&s.title);
                let color = if s.color.is_empty() { default_color.to_string() } else { s.color.clone() };
                let level = s.proficiency_level.min(100) as usize;
                let filled = level / 5;
                let bar = format!("{}{}", "█".repeat(filled), "░".repeat(20 - filled));
                view! {
                    <a
                        href=s.url.clone()
                        target="_blank"
                        rel="noopener noreferrer"
                        title=s.proficiency.clone()
                        class="grid grid-cols-[1.5rem_1fr_3rem] md:grid-cols-[1.5rem_10rem_1fr_3rem] items-center gap-x-3 gap-y-1 py-2 px-2 rounded hover:bg-bg"
                    >
                        <Icon icon=icon class=color width="20" height="20"/>
                        <span class="text-fg">{s.title.clone()}</span>
                        <span class="hidden md:block text-accent tracking-tighter overflow-hidden whitespace-nowrap">{bar}</span>
                        <span class="text-muted text-right">{format!("{level}%")}</span>
                        <div class="md:hidden col-span-3 h-1.5 bg-line rounded-full overflow-hidden">
                            <div class="h-full bg-accent rounded-full" style=format!("width: {level}%")></div>
                        </div>
                    </a>
                }
            })
            .collect_view()
    };

    view! {
        <Section id="skills" title="skills" command="cat skills.json">
            <div class="font-mono">
                <div class="flex flex-wrap gap-2 mb-6">{tabs}</div>
                <div class="flex flex-col">{rows}</div>
            </div>
        </Section>
    }
}
