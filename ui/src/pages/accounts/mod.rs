//! Comptes : liste, création, fiche détaillée par nature de compte.

mod asset_search;
mod checking;
mod create;
mod detail;
mod list;
mod pei;
mod quick_balance;
mod savings;
mod securities;
mod settings;
mod transfers;

pub use detail::AccountDetailPage;
pub use list::AccountsPage;
pub use transfers::{ProjectFlag, TransferSheet};
