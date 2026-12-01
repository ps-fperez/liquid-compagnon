use lc_shared_dto::{Decimal, MovementDto, NaiveDate, UpcomingChargeDto};
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use super::savings::BalanceSheet;
use super::transfers::MovementFeed;
use crate::components::style::{BTN_SECONDARY, SECTION_TITLE};
use crate::components::{Amount, Card, cascade};
use crate::format;
use crate::icons::{Icon, IconName};

/// Dans la carte principale : charges à venir ce mois-ci et disponible après charges (spec
/// indicative-charges : « Disponible »).
pub fn available_after_charges(
    balance: Decimal,
    upcoming: &[UpcomingChargeDto],
) -> impl IntoView + use<> {
    let total: Decimal = upcoming.iter().map(|c| c.amount).sum();
    let available = balance - total;
    let short = available.is_sign_negative() && !available.is_zero();
    view! {
        <div class="flex flex-col gap-1.5 border-t border-line pt-2.5 text-sm">
            <span class="flex items-center justify-between">
                <span class="text-muted">"Charges à venir ce mois"</span>
                <Amount value=-total signed=true />
            </span>
            <span class="flex items-center justify-between">
                <span class="font-medium">"Disponible après charges"</span>
                <Amount value=available class=format!("text-lg font-bold {}", if short { "text-loss" } else { "text-gain" }) />
            </span>
        </div>
    }
}

/// Fiche d'un compte courant (spec checking-register) : entrées et sorties, mouvements depuis le
/// solde de départ, charges à venir (indicatives), recalage du solde.
#[component]
pub fn CheckingDetails(
    account_id: String,
    balance: Decimal,
    reference_balance: Decimal,
    reference_on: NaiveDate,
    movements: Vec<MovementDto>,
    upcoming_charges: Vec<UpcomingChargeDto>,
    on_saved: Callback<()>,
) -> impl IntoView {
    let balance_open = RwSignal::new(false);
    let navigate = StoredValue::new_local(use_navigate());
    // Même parcours que la saisie rapide : ce compte courant est proposé par défaut.
    let go = move |kind: &'static str| {
        let target = format!("/budget?saisie={kind}&n={}", js_sys::Date::now() as u64);
        navigate.with_value(|navigate| navigate(&target, Default::default()));
    };
    let add_expense = Callback::new(move |_: ()| go("sortie"));
    let has_upcoming = !upcoming_charges.is_empty();

    view! {
        <div class="grid grid-cols-2 gap-2">
            <button
                class="flex min-h-14 items-center justify-center gap-2 rounded-[14px] border border-gain/40 bg-gain/10 font-semibold text-gain transition active:scale-[0.98]"
                on:click=move |_| go("entree")
            >
                <Icon name=IconName::ArrowIn class="size-5" />
                "Entrée"
            </button>
            <button
                class="flex min-h-14 items-center justify-center gap-2 rounded-[14px] border border-loss/40 bg-loss/10 font-semibold text-loss transition active:scale-[0.98]"
                on:click=move |_| go("sortie")
            >
                <Icon name=IconName::ArrowOut class="size-5" />
                "Sortie"
            </button>
        </div>

        {has_upcoming.then(|| view! {
            <section class="flex flex-col gap-2">
                <h2 class=SECTION_TITLE>"Charges à venir ce mois"</h2>
                <Card class="flex flex-col divide-y divide-line px-3 py-1">
                    {upcoming_charges.into_iter().enumerate().map(|(index, charge)| view! {
                        <div class="flex min-h-12 animate-rise items-center gap-2.5 py-2" style=cascade(index)>
                            <span class="flex size-8 shrink-0 items-center justify-center rounded-[10px] bg-primary/15 text-primary-soft">
                                <Icon name=IconName::Calendar class="size-4" />
                            </span>
                            <span class="flex min-w-0 flex-1 flex-col">
                                <span class="truncate text-sm">{charge.label}</span>
                                <span class="text-[11px] text-muted">{format!("prévue le {}", format::day_month(charge.date))}</span>
                            </span>
                            <Amount value=-charge.amount signed=true class="text-sm" />
                        </div>
                    }).collect_view()}
                </Card>
                <p class="px-1 text-xs text-muted">"Indicatif : le solde ne bouge que quand vous saisissez la sortie."</p>
            </section>
        })}

        <MovementFeed
            movements=movements
            since=Some(reference_on)
            empty_body="Vos entrées, sorties et virements apparaîtront ici et feront évoluer le solde."
            empty_action="Ajouter une sortie"
            on_empty_action=add_expense
        />

        <Card class="flex flex-col gap-2">
            <div class="flex items-center justify-between text-sm">
                <span class="text-muted">"Solde de départ"</span>
                <span class="flex items-baseline gap-2">
                    <Amount value=reference_balance class="font-medium" />
                    <span class="text-xs text-muted">{format!("le {}", format::day_month(reference_on))}</span>
                </span>
            </div>
            <p class="text-xs text-muted">
                "Le solde évolue avec vos entrées, sorties et virements. Recalez-le seulement s'il s'écarte de votre banque."
            </p>
        </Card>

        <button class=BTN_SECONDARY on:click=move |_| balance_open.set(true)>"Recaler le solde"</button>
        <BalanceSheet open=balance_open account_id=account_id current=balance allow_negative=true on_saved=on_saved />
    }
}
