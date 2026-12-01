//! Projets-enveloppes (spec project-envelopes) : avancement, enveloppe, dépenses prévues et
//! rappels ; liste dans Projection, anneaux et rappels sur l'accueil.

use lc_shared_dto::{
    Decimal, EndpointDto, IdInput, NaiveDate, PlannedDoneInput, PlannedDto, PlannedInput,
    PlannedRefInput, ProjectArchiveInput, ProjectDto, ProjectInput, ReminderDto,
};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;

use super::accounts::TransferSheet;
use crate::api;
use crate::components::Busy;
use crate::components::amount_hint;
use crate::components::style::{
    BTN_DANGER, BTN_GHOST, BTN_PRIMARY, BTN_SECONDARY, KICKER, SECTION_TITLE,
};
use crate::components::toast;
use crate::components::{Amount, BottomSheet, Card, EmptyState, Field, HeroCard, cascade};
use crate::format;
use crate::icons::{Icon, IconName};
use crate::util::{Loaded, current_month, load, run_action, today};

/// Anneau de progression qui se remplit depuis zéro à l'affichage ; il s'illumine à 100 %.
#[component]
pub fn ProjectRing(percent: Decimal, #[prop(default = 64)] size: u32) -> impl IntoView {
    let reached = percent >= Decimal::ONE_HUNDRED;
    let stroke = if size >= 100 { 9.0 } else { 6.0 };
    let radius = f64::from(size) / 2.0 - stroke;
    let circumference = 2.0 * std::f64::consts::PI * radius;
    let fraction = (crate::charts::to_f64(percent) / 100.0).clamp(0.0, 1.0);
    let filled = RwSignal::new(false);
    request_animation_frame(move || {
        let _ = filled.try_set(true);
    });
    let center = f64::from(size) / 2.0;
    let color = if reached {
        "var(--color-gain)"
    } else {
        "var(--color-primary)"
    };
    view! {
        <span class=format!("relative inline-flex shrink-0 items-center justify-center {}", if reached { "animate-ring-glow" } else { "" }) style=format!("width: {size}px; height: {size}px")>
            <svg width=size height=size viewBox=format!("0 0 {size} {size}") class="-rotate-90" aria-hidden="true">
                <circle cx=center cy=center r=radius fill="none" stroke="var(--color-surface-raised)" stroke-width=stroke />
                <circle
                    cx=center cy=center r=radius fill="none" stroke=color stroke-width=stroke stroke-linecap="round"
                    stroke-dasharray=circumference
                    style=move || format!(
                        "stroke-dashoffset: {:.2}; transition: stroke-dashoffset 1200ms cubic-bezier(0.2, 0.8, 0.2, 1){}",
                        circumference * (1.0 - if filled.get() { fraction } else { 0.0 }),
                        if size >= 100 && !reached { "; filter: drop-shadow(0 0 6px rgb(168 85 247 / 0.6))" } else { "" },
                    )
                />
            </svg>
            <span class=format!("absolute font-bold tabular-nums {}", if size >= 100 { "text-2xl" } else { "text-xs" })>{format::percent(percent.round(), 0)}</span>
        </span>
    }
}

/// Projets de l'onglet Projection : liste détaillée et création.
#[component]
pub fn ProjectsSection(#[prop(optional)] open_new: bool) -> impl IntoView {
    let projects: Loaded<Vec<ProjectDto>> = RwSignal::new(None);
    let reload = Callback::new(move |_: ()| load(projects, api::list_projects));
    reload.run(());
    let new_open = RwSignal::new(open_new);
    view! {
        <section class="flex flex-col gap-2">
            <div class="flex items-center justify-between">
                <h2 class=SECTION_TITLE>"Projets"</h2>
                <button class=BTN_GHOST on:click=move |_| new_open.set(true)>"Nouveau projet"</button>
            </div>
            {move || {
                let list = projects.get().and_then(Result::ok).unwrap_or_default();
                if list.is_empty() {
                    return view! {
                        <EmptyState
                            title="Lancez un projet"
                            body="Voyage, travaux, apport : mettez de l'argent de côté dans son enveloppe et fléchez les dépenses déjà faites, l'application suit ce qui est réuni et ce qu'il reste à trouver."
                            action="Créer un projet"
                            on_action=Callback::new(move |_| new_open.set(true))
                        />
                    }.into_any();
                }
                list.into_iter().enumerate().map(|(index, project)| view! {
                    <div class="animate-rise" style=cascade(index)>
                        <ProjectCard project=project on_saved=reload />
                    </div>
                }).collect_view().into_any()
            }}
        </section>
        <ProjectSheet open=new_open existing=None on_saved=reload />
    }
}

#[component]
fn ProjectCard(project: ProjectDto, on_saved: Callback<()>) -> impl IntoView {
    let edit_open = RwSignal::new(false);
    let editable = project.clone();
    let feed_open = RwSignal::new(false);
    let planned_open = RwSignal::new(false);
    let editing_planned = RwSignal::new(None::<PlannedDto>);
    let deadline = project
        .deadline
        .as_deref()
        .map(|m| format!(" · {}", format::month_label(m)));
    let project_id = StoredValue::new(project.id.clone());
    let envelope = EndpointDto::Project(project.id.clone());
    let row = |label: &'static str, value: Decimal, strong: bool| {
        view! {
            <span class="flex items-center justify-between">
                <span class=if strong { "" } else { "text-muted" }>{label}</span>
                <Amount value=value whole=true class=if strong { "font-bold" } else { "" } />
            </span>
        }
    };
    view! {
        <div class="flex flex-col gap-2.5">
            <HeroCard class="items-center gap-2 text-center">
                <ProjectRing percent=project.percent size=112 />
                <span class="text-lg font-bold">{project.name.clone()}</span>
                <span class="text-xs text-muted">
                    <Amount value=project.gathered whole=true class="font-semibold text-ink" /> " réunis sur " <Amount value=project.target whole=true /> {deadline}
                </span>
            </HeroCard>
            <Card class="flex flex-col gap-2 text-sm">
                {(!project.envelope.is_zero()).then(|| row("Dans l'enveloppe", project.envelope, false))}
                {(!project.planned_to_pay.is_zero()).then(|| row("Prévu à payer", project.planned_to_pay, false))}
                {row("Reste à trouver", project.remaining, true)}
                {project.required_monthly.filter(|m| !m.is_zero()).map(|m| view! {
                    <span class="flex justify-between"><span class="text-muted">"Effort nécessaire"</span><span><Amount value=m whole=true /> "/mois"</span></span>
                })}
            </Card>
            {(!project.planned.is_empty()).then(|| view! {
                <span class=KICKER>"Dépenses prévues"</span>
                <Card class="flex flex-col divide-y divide-line px-3 py-1">
                    {project.planned.iter().map(|planned| {
                        let open_it = planned.clone();
                        let when = planned.remind_on.map(|d| format!("rappel le {}", format::day_month(d)));
                        view! {
                            <button
                                class="flex min-h-12 items-center gap-2.5 py-2 text-left"
                                on:click=move |_| editing_planned.set(Some(open_it.clone()))
                            >
                                <span class=format!("flex size-8 shrink-0 items-center justify-center rounded-[10px] {}", if planned.done { "bg-gain/15 text-gain" } else { "bg-primary/15 text-primary-soft" })>
                                    <Icon name=if planned.done { IconName::Check } else { IconName::Calendar } class="size-4" />
                                </span>
                                <span class="flex min-w-0 flex-1 flex-col">
                                    <span class=format!("truncate text-sm {}", if planned.done { "text-muted line-through" } else { "" })>{planned.label.clone()}</span>
                                    {when.map(|w| view! { <span class="text-[11px] text-muted">{w}</span> })}
                                </span>
                                <Amount value=planned.amount whole=true class="text-sm" />
                            </button>
                        }
                    }).collect_view()}
                </Card>
            })}
            <div class="grid grid-cols-2 gap-2">
                <button class=BTN_PRIMARY on:click=move |_| feed_open.set(true)>
                    <Icon name=IconName::ArrowIn class="size-5" />
                    "Alimenter"
                </button>
                <button class=BTN_SECONDARY on:click=move |_| planned_open.set(true)>"Dépense prévue"</button>
            </div>
            <button class=BTN_GHOST on:click=move |_| edit_open.set(true)>"Modifier le projet"</button>
        </div>
        <TransferSheet open=feed_open to=Some(envelope) on_saved=on_saved />
        <PlannedSheet open=planned_open project_id=project_id.get_value() existing=None on_saved=on_saved />
        {move || editing_planned.get().map(|planned| {
            let open = RwSignal::new(true);
            Effect::new(move |_| if !open.get() { editing_planned.set(None) });
            view! { <PlannedSheet open=open project_id=project_id.get_value() existing=Some(planned) on_saved=on_saved /> }
        })}
        <ProjectSheet open=edit_open existing=Some(editable) on_saved=on_saved />
    }
}

/// Création (`existing` absent) ou modification d'un projet.
#[component]
fn ProjectSheet(
    open: RwSignal<bool>,
    existing: Option<ProjectDto>,
    on_saved: Callback<()>,
) -> impl IntoView {
    let title = if existing.is_some() {
        "Projet"
    } else {
        "Nouveau projet"
    };
    let existing = StoredValue::new(existing);
    view! {
        <BottomSheet open=open title=title>
            {move || view! { <ProjectForm open=open existing=existing.get_value() on_saved=on_saved /> }}
        </BottomSheet>
    }
}

#[component]
fn ProjectForm(
    open: RwSignal<bool>,
    existing: Option<ProjectDto>,
    on_saved: Callback<()>,
) -> impl IntoView {
    let editing = existing.is_some();
    let name = RwSignal::new(
        existing
            .as_ref()
            .map(|p| p.name.clone())
            .unwrap_or_default(),
    );
    let target = RwSignal::new(
        existing
            .as_ref()
            .map(|p| format::quantity(p.target))
            .unwrap_or_default(),
    );
    let deadline = RwSignal::new(
        existing
            .as_ref()
            .and_then(|p| p.deadline.clone())
            .unwrap_or_default(),
    );
    let initial = RwSignal::new(
        existing
            .as_ref()
            .filter(|p| !p.initial.is_zero())
            .map(|p| format::quantity(p.initial))
            .unwrap_or_default(),
    );
    let error = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);
    let project_id = StoredValue::new(existing.map(|p| p.id));
    // Effort mensuel pendant la saisie : (visé − déjà réuni) / mois jusqu'à l'échéance.
    let effort = Signal::derive(move || {
        let target = format::parse_amount(&target.get()).ok()?;
        let initial = format::parse_amount(&initial.get()).unwrap_or_default();
        let months = format::months_between(&current_month(), &deadline.get())?.max(1);
        let remaining = (target - initial).max(Decimal::ZERO);
        Some(format!(
            "Effort nécessaire : {}/mois pendant {months} mois",
            format::amount((remaining / Decimal::from(months)).round_dp(2))
        ))
    });
    let submit = move |_| {
        let target = match format::parse_amount(&target.get_untracked()) {
            Ok(amount) => amount,
            Err(message) => return error.set(Some(message)),
        };
        let raw_initial = initial.get_untracked();
        let initial = if raw_initial.trim().is_empty() {
            Decimal::ZERO
        } else {
            match format::parse_amount(&raw_initial) {
                Ok(amount) => amount,
                Err(message) => return error.set(Some(format!("Déjà réuni : {message}"))),
            }
        };
        let input = ProjectInput {
            id: project_id.get_value(),
            name: name.get_untracked(),
            target,
            deadline: Some(deadline.get_untracked()).filter(|d| !d.trim().is_empty()),
            initial,
        };
        run_action(busy, error, api::save_project(input), move |_: String| {
            toast::success(if editing {
                "Projet modifié"
            } else {
                "Projet créé"
            });
            open.set(false);
            on_saved.run(());
        });
    };
    let archive = move |_| {
        let Some(id) = project_id.get_value() else {
            return;
        };
        run_action(
            busy,
            error,
            api::archive_project(ProjectArchiveInput { id, archived: true }),
            move |()| {
                toast::success("Projet archivé");
                open.set(false);
                on_saved.run(());
            },
        );
    };
    let remove = move |_| {
        let Some(id) = project_id.get_value() else {
            return;
        };
        run_action(
            busy,
            error,
            api::delete_project(IdInput { id }),
            move |()| {
                toast::success("Projet supprimé");
                open.set(false);
                on_saved.run(());
            },
        );
    };
    view! {
        <div class="flex flex-col gap-4">
            <Field label="Nom" value=name placeholder="Japon" />
            <Field label="Montant visé" value=target input_mode="decimal" suffix="€" large=true hint=Signal::derive(move || Some(amount_hint(&target.get()))) />
            <Field label="Déjà réuni (facultatif)" value=initial input_mode="decimal" suffix="€" hint="Ce qui est déjà payé ou mis de côté avant de suivre le projet ici." />
            <Field label="Échéance (facultatif)" value=deadline input_type="month" hint=effort />
            <p class="min-h-5 text-sm text-loss" role="alert">{move || error.get()}</p>
            <button class=BTN_PRIMARY disabled=move || busy.get() on:click=submit><Busy busy=busy />"Enregistrer le projet"</button>
            {editing.then(|| view! {
                <button class=BTN_SECONDARY disabled=move || busy.get() on:click=archive><Busy busy=busy />"Archiver (projet terminé)"</button>
                <button class=BTN_DANGER disabled=move || busy.get() on:click=remove><Busy busy=busy />"Supprimer ce projet"</button>
            })}
        </div>
    }
}

/// Ajout (`existing` absent) ou modification d'une dépense prévue.
#[component]
fn PlannedSheet(
    open: RwSignal<bool>,
    project_id: String,
    existing: Option<PlannedDto>,
    on_saved: Callback<()>,
) -> impl IntoView {
    let title = if existing.is_some() {
        "Dépense prévue"
    } else {
        "Nouvelle dépense prévue"
    };
    let existing = StoredValue::new(existing);
    let project_id = StoredValue::new(project_id);
    view! {
        <BottomSheet open=open title=title>
            {move || view! { <PlannedForm open=open project_id=project_id.get_value() existing=existing.get_value() on_saved=on_saved /> }}
        </BottomSheet>
    }
}

#[component]
fn PlannedForm(
    open: RwSignal<bool>,
    project_id: String,
    existing: Option<PlannedDto>,
    on_saved: Callback<()>,
) -> impl IntoView {
    let editing = existing.is_some();
    let done = existing.as_ref().is_some_and(|p| p.done);
    let label = RwSignal::new(
        existing
            .as_ref()
            .map(|p| p.label.clone())
            .unwrap_or_default(),
    );
    let amount = RwSignal::new(
        existing
            .as_ref()
            .map(|p| format::quantity(p.amount))
            .unwrap_or_default(),
    );
    let remind_on = RwSignal::new(
        existing
            .as_ref()
            .and_then(|p| p.remind_on)
            .map(|d| d.to_string())
            .unwrap_or_default(),
    );
    let error = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);
    let ids = StoredValue::new((project_id, existing.map(|p| p.id)));
    let submit = move |_| {
        let amount = match format::parse_amount(&amount.get_untracked()) {
            Ok(amount) => amount,
            Err(message) => return error.set(Some(message)),
        };
        let raw_date = remind_on.get_untracked();
        let remind_on = if raw_date.trim().is_empty() {
            None
        } else {
            match NaiveDate::parse_from_str(raw_date.trim(), "%Y-%m-%d") {
                Ok(date) => Some(date),
                Err(_) => return error.set(Some("Date de rappel invalide".into())),
            }
        };
        let (project_id, id) = ids.get_value();
        let input = PlannedInput {
            project_id,
            id,
            label: label.get_untracked(),
            amount,
            remind_on,
        };
        run_action(busy, error, api::save_planned(input), move |_: String| {
            toast::success("Dépense prévue enregistrée");
            open.set(false);
            on_saved.run(());
        });
    };
    let toggle_done = move |_| {
        let (project_id, Some(id)) = ids.get_value() else {
            return;
        };
        run_action(
            busy,
            error,
            api::set_planned_done(PlannedDoneInput {
                project_id,
                id,
                done: !done,
            }),
            move |()| {
                toast::success(if done {
                    "Dépense remise à faire"
                } else {
                    "Dépense marquée faite"
                });
                open.set(false);
                on_saved.run(());
            },
        );
    };
    let remove = move |_| {
        let (project_id, Some(id)) = ids.get_value() else {
            return;
        };
        run_action(
            busy,
            error,
            api::delete_planned(PlannedRefInput { project_id, id }),
            move |()| {
                toast::success("Dépense prévue supprimée");
                open.set(false);
                on_saved.run(());
            },
        );
    };
    view! {
        <div class="flex flex-col gap-4">
            <Field label="Libellé" value=label placeholder="Ryokan" />
            <Field label="Montant estimé" value=amount input_mode="decimal" suffix="€" hint=Signal::derive(move || Some(amount_hint(&amount.get()))) />
            <Field label="Me le rappeler le (facultatif)" value=remind_on input_type="date" hint="L'accueil vous le rappellera à partir de cette date, jusqu'à ce que ce soit fait." />
            <p class="min-h-5 text-sm text-loss" role="alert">{move || error.get()}</p>
            <button class=BTN_PRIMARY disabled=move || busy.get() on:click=submit><Busy busy=busy />"Enregistrer"</button>
            {editing.then(|| view! {
                <button class=BTN_SECONDARY disabled=move || busy.get() on:click=toggle_done><Busy busy=busy />{if done { "Remettre à faire" } else { "C'est fait" }}</button>
                <button class=BTN_DANGER disabled=move || busy.get() on:click=remove><Busy busy=busy />"Supprimer"</button>
            })}
        </div>
    }
}

/// Aperçu de l'accueil : anneaux défilant horizontalement et accès « Tout voir ».
#[component]
pub fn ProjectsPreview() -> impl IntoView {
    let projects: Loaded<Vec<ProjectDto>> = RwSignal::new(None);
    load(projects, api::list_projects);
    view! {
        <section class="flex flex-col gap-2">
            <div class="flex items-center justify-between">
                <h2 class=SECTION_TITLE>"Projets"</h2>
                <A href="/projection" attr:class="text-sm text-secondary-light">"Tout voir"</A>
            </div>
            {move || match projects.get() {
                None | Some(Err(_)) => None,
                Some(Ok(list)) if list.is_empty() => Some(view! {
                    <EmptyState
                        title="Lancez un projet"
                        body="Mettez de côté pour un voyage ou un achat, hors patrimoine disponible."
                        action="Créer un projet"
                        href="/projection?projet=nouveau"
                    />
                }.into_any()),
                Some(Ok(list)) => Some(view! {
                    <div class="-mx-4 flex snap-x gap-2 overflow-x-auto px-4 pb-1">
                        {list.into_iter().enumerate().map(|(index, project)| view! {
                            <A href="/projection" attr:class="flex w-36 shrink-0 snap-start animate-rise flex-col items-center gap-2 rounded-2xl border border-line bg-surface p-3 text-center" attr:style=cascade(index)>
                                <ProjectRing percent=project.percent size=72 />
                                <span class="w-full truncate text-sm font-medium">{project.name}</span>
                                <span class="text-xs text-muted"><Amount value=project.remaining whole=true /> " à trouver"</span>
                            </A>
                        }).collect_view()}
                    </div>
                }.into_any()),
            }}
        </section>
    }
}

/// Rappels des dépenses prévues échues (spec project-envelopes : « Ryokan »).
#[component]
pub fn ProjectReminders() -> impl IntoView {
    let reminders: Loaded<Vec<ReminderDto>> = RwSignal::new(None);
    let reload = move || load(reminders, api::list_reminders);
    reload();
    let done = move |reminder: ReminderDto| {
        spawn_local(async move {
            let input = PlannedDoneInput {
                project_id: reminder.project_id,
                id: reminder.planned_id,
                done: true,
            };
            match api::set_planned_done(input).await {
                Ok(()) => {
                    toast::success("C'est noté");
                    reload();
                }
                Err(failure) => toast::error(failure.message),
            }
        });
    };
    let today = today();
    move || {
        let list = reminders.get().and_then(Result::ok).unwrap_or_default();
        (!list.is_empty()).then(|| view! {
            <div class="flex flex-col gap-2">
                {list.into_iter().map(|reminder| {
                    let late = reminder.remind_on.is_some_and(|d| d < today);
                    let item = reminder.clone();
                    view! {
                        <div class="flex animate-rise items-center gap-3 rounded-[14px] border border-primary/40 bg-primary/10 px-3 py-2.5">
                            <Icon name=IconName::Calendar class="size-5 shrink-0 text-primary-soft" />
                            <span class="flex min-w-0 flex-1 flex-col">
                                <span class="truncate text-sm font-medium">{format!("{} : {}", reminder.project_name, reminder.label)}</span>
                                <span class="text-xs text-muted">
                                    <Amount value=reminder.amount whole=true /> " prévus"
                                    {late.then(|| reminder.remind_on.map(|d| format!(" · depuis le {}", format::day_month(d))))}
                                </span>
                            </span>
                            <button class="min-h-11 shrink-0 rounded-xl px-3 text-sm font-semibold text-primary-soft active:bg-primary/15" on:click=move |_| done(item.clone())>
                                "C'est fait"
                            </button>
                        </div>
                    }
                }).collect_view()}
            </div>
        })
    }
}
