use lc_shared_dto::{
    AccountOptionDto, BudgetSummaryDto, IdInput, IncomeKindDto, NaiveDate, OneOffIncomeDto,
    OneOffIncomeInput,
};
use leptos::prelude::*;

use crate::api;
use crate::components::Busy;
use crate::components::amount_hint;
use crate::components::style::{BTN_DANGER, BTN_GHOST, BTN_PRIMARY, LABEL, SECTION_TITLE};
use crate::components::toast;
use crate::components::{Amount, BottomSheet, Card, EmptyState, Field, cascade};
use crate::format;
use crate::util::{Loaded, current_month, run_action, today, undo};

use super::account_choice::{AccountChoice, AccountSelection, resolve};

/// Entrées d'argent du mois (spec checking-register) : salaire attribué au mois, primes,
/// remboursements…
#[component]
pub fn IncomesSection(
    summary: Loaded<BudgetSummaryDto>,
    incomes: Loaded<Vec<OneOffIncomeDto>>,
    checking: Signal<Vec<AccountOptionDto>>,
    open_income: RwSignal<bool>,
    /// Type proposé à l'ouverture de la feuille (« Salaire » depuis l'invite du reste à dépenser).
    income_kind: RwSignal<IncomeKindDto>,
    on_saved: Callback<()>,
) -> impl IntoView {
    let editing_income = RwSignal::new(None::<OneOffIncomeDto>);
    let add_salary = Callback::new(move |_: ()| {
        income_kind.set(IncomeKindDto::Salary);
        open_income.set(true);
    });
    let estimated = move || {
        summary
            .get()
            .and_then(Result::ok)
            .filter(|s| s.salary_estimated)
            .map(|s| s.salary)
    };

    view! {
        <section class="flex flex-col gap-2">
            <div class="flex items-center justify-between">
                <h2 class=SECTION_TITLE>"Entrées du mois"</h2>
                <button
                    class=BTN_GHOST
                    aria-label="Ajouter une entrée"
                    on:click=move |_| {
                        income_kind.set(IncomeKindDto::Salary);
                        open_income.set(true);
                    }
                >
                    "Ajouter"
                </button>
            </div>
            {move || estimated().map(|salary| view! {
                <p class="px-1 text-xs text-muted">
                    "Salaire du mois pas encore saisi : le budget utilise votre dernier salaire ("
                    <Amount value=salary />
                    ")."
                </p>
            })}
            {move || {
                let list = incomes.get().and_then(Result::ok).unwrap_or_default();
                if list.is_empty() {
                    return view! {
                        <EmptyState
                            title="Aucune entrée ce mois-ci"
                            body="Saisissez votre salaire quand il arrive : son montant réel sert au budget du mois."
                            action="Ajouter mon salaire"
                            on_action=add_salary
                        />
                    }
                    .into_any();
                }
                view! {
                    <Card class="flex flex-col p-2">
                        {list.into_iter().enumerate().map(|(index, income)| {
                            let open = income.clone();
                            let detail = match (income.kind, income.period.as_deref()) {
                                (IncomeKindDto::Salary, Some(period)) => format!(
                                    "Salaire de {} · versé le {}",
                                    format::month_label(period),
                                    format::day_month(income.date),
                                ),
                                (kind, _) => format!("{} · {}", kind.label(), format::day_month(income.date)),
                            };
                            view! {
                                <button
                                    class="flex min-h-12 animate-rise items-center justify-between rounded-xl px-2 text-left active:bg-surface-raised"
                                    style=cascade(index)
                                    on:click=move |_| editing_income.set(Some(open.clone()))
                                >
                                    <span class="flex min-w-0 flex-col">
                                        <span class="truncate text-sm">{income.label}</span>
                                        <span class="truncate text-xs text-muted">{detail}</span>
                                    </span>
                                    <Amount value=income.amount signed=true class="text-gain" />
                                </button>
                            }
                        }).collect_view()}
                    </Card>
                }
                .into_any()
            }}
        </section>

        <IncomeSheet open=open_income checking=checking kind=income_kind existing=None on_saved=on_saved />
        {move || editing_income.get().map(|income| {
            let open = RwSignal::new(true);
            let kind = RwSignal::new(income.kind);
            Effect::new(move |_| if !open.get() { editing_income.set(None) });
            view! { <IncomeSheet open=open checking=checking kind=kind existing=Some(income) on_saved=on_saved /> }
        })}
    }
}

/// Feuille d'une entrée : type, montant, mois d'attribution d'un salaire, date, compte crédité.
#[component]
pub fn IncomeSheet(
    open: RwSignal<bool>,
    checking: Signal<Vec<AccountOptionDto>>,
    kind: RwSignal<IncomeKindDto>,
    existing: Option<OneOffIncomeDto>,
    on_saved: Callback<()>,
) -> impl IntoView {
    let existing = StoredValue::new(existing);
    let title = if existing.with_value(Option::is_some) {
        "Entrée"
    } else {
        "Nouvelle entrée"
    };
    view! {
        <BottomSheet open=open title=title>
            {move || view! { <IncomeForm open=open checking=checking kind=kind existing=existing.get_value() on_saved=on_saved /> }}
        </BottomSheet>
    }
}

#[component]
fn IncomeForm(
    open: RwSignal<bool>,
    checking: Signal<Vec<AccountOptionDto>>,
    kind: RwSignal<IncomeKindDto>,
    existing: Option<OneOffIncomeDto>,
    on_saved: Callback<()>,
) -> impl IntoView {
    let editing = existing.is_some();
    let account: AccountSelection = RwSignal::new(existing.as_ref().map(|i| i.account_id.clone()));
    // Le libellé suit le type tant qu'il n'a pas été personnalisé.
    let label = RwSignal::new(
        existing
            .as_ref()
            .map(|i| i.label.clone())
            .unwrap_or_else(|| kind.get_untracked().label().to_string()),
    );
    let amount = RwSignal::new(
        existing
            .as_ref()
            .map(|i| format::quantity(i.amount))
            .unwrap_or_default(),
    );
    let date = RwSignal::new(
        existing
            .as_ref()
            .map_or_else(today, |i| i.date)
            .format("%Y-%m-%d")
            .to_string(),
    );
    let period = RwSignal::new(
        existing
            .as_ref()
            .and_then(|i| i.period.clone())
            .unwrap_or_else(current_month),
    );
    let error = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);
    let id = StoredValue::new(existing.map(|i| i.id));
    let choose = move |chosen: IncomeKindDto| {
        let current = label.get_untracked();
        if current.trim().is_empty() || IncomeKindDto::ALL.iter().any(|k| k.label() == current) {
            label.set(chosen.label().to_string());
        }
        kind.set(chosen);
    };

    let submit = move |_| {
        let parsed_amount = match format::parse_amount(&amount.get_untracked()) {
            Ok(amount) => amount,
            Err(message) => return error.set(Some(message)),
        };
        let Ok(date) = NaiveDate::parse_from_str(&date.get_untracked(), "%Y-%m-%d") else {
            return error.set(Some("Date invalide".into()));
        };
        let chosen = kind.get_untracked();
        let input = OneOffIncomeInput {
            id: id.get_value(),
            label: Some(label.get_untracked())
                .filter(|l| !l.trim().is_empty())
                .unwrap_or_else(|| chosen.label().to_string()),
            amount: parsed_amount,
            date,
            account_id: resolve(account.get_untracked(), &checking.get_untracked()),
            kind: chosen,
            period: (chosen == IncomeKindDto::Salary).then(|| period.get_untracked()),
        };
        run_action(
            busy,
            error,
            api::upsert_one_off_income(input),
            move |id: String| {
                let message = format!(
                    "{} de {} enregistrée",
                    chosen.label(),
                    format::amount(parsed_amount)
                );
                if editing {
                    toast::success("Entrée modifiée");
                } else {
                    toast::success_with_undo(
                        message,
                        undo(api::delete_one_off_income, id, "Entrée annulée", on_saved),
                    );
                }
                open.set(false);
                on_saved.run(());
            },
        );
    };
    let remove = move |_| {
        let Some(id) = id.get_value() else { return };
        run_action(
            busy,
            error,
            api::delete_one_off_income(IdInput { id }),
            move |()| {
                toast::success("Entrée supprimée");
                open.set(false);
                on_saved.run(());
            },
        );
    };
    let chip_class = |active: bool| {
        format!(
            "min-h-11 rounded-xl border px-4 text-sm transition {}",
            if active {
                "border-primary bg-primary/15 text-ink"
            } else {
                "border-line text-muted"
            }
        )
    };
    view! {
        <div class="flex flex-col gap-4">
            <div class="flex flex-col gap-1.5">
                <span class=LABEL>"Type"</span>
                <div class="flex flex-wrap gap-2" role="radiogroup" aria-label="Type d'entrée">
                    {IncomeKindDto::ALL.into_iter().map(|k| view! {
                        <button
                            role="radio"
                            aria-checked=move || (kind.get() == k).to_string()
                            class=move || chip_class(kind.get() == k)
                            on:click=move |_| choose(k)
                        >
                            {k.label()}
                        </button>
                    }).collect_view()}
                </div>
            </div>
            <Field label="Montant" value=amount input_mode="decimal" suffix="€" large=true hint=Signal::derive(move || Some(amount_hint(&amount.get()))) />
            <Show when=move || kind.get() == IncomeKindDto::Salary>
                <div class="animate-fade-in">
                    <Field label="Salaire du mois de" value=period input_type="month" hint="Le mois que ce salaire paie, même s'il arrive la veille." />
                </div>
            </Show>
            <Field label="Date" value=date input_type="date" />
            <Field label="Libellé" value=label />
            <AccountChoice label="Versé sur" options=checking selection=account />
            <p class="min-h-5 text-sm text-loss" role="alert">{move || error.get()}</p>
            <button class=BTN_PRIMARY disabled=move || busy.get() on:click=submit><Busy busy=busy />"Enregistrer l'entrée"</button>
            {editing.then(|| view! { <button class=BTN_DANGER disabled=move || busy.get() on:click=remove><Busy busy=busy />"Supprimer"</button> })}
        </div>
    }
}
