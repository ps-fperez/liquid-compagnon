//! Objectifs d'épargne.

use lc_application::goals::GoalInput as UseCaseGoalInput;
use lc_domain::{AccountId, GoalId, Money};
use lc_shared_dto::*;

use super::{AppState, blocking, unlocked};
use crate::error::{CommandResult, app_error};
use crate::mapping::{self, id, month};

#[tauri::command]
pub async fn list_goals(state: AppState<'_>) -> CommandResult<Vec<GoalDto>> {
    let services = unlocked(&state)?;
    let report = services.goals.report().await.map_err(app_error)?;
    let accounts = services.accounts.list_accounts(false).map_err(app_error)?;
    Ok(report
        .goals
        .iter()
        .map(|progress| mapping::goal_dto(progress, &accounts))
        .collect())
}

#[tauri::command]
pub async fn save_goal(state: AppState<'_>, input: GoalInput) -> CommandResult<String> {
    blocking(unlocked(&state)?, move |services| {
        let goal = UseCaseGoalInput {
            name: input.name,
            target: Money::new(input.target),
            deadline: input.deadline.as_deref().map(month).transpose()?,
            accounts: input
                .account_ids
                .iter()
                .map(|raw| id(raw, AccountId::from_uuid))
                .collect::<CommandResult<_>>()?,
        };
        match input.id.as_deref() {
            Some(raw) => {
                let goal_id = id(raw, GoalId::from_uuid)?;
                services
                    .goals
                    .update_goal(goal_id, goal)
                    .map_err(app_error)?;
                Ok(goal_id.to_string())
            }
            None => services
                .goals
                .create_goal(goal)
                .map(|goal_id| goal_id.to_string())
                .map_err(app_error),
        }
    })
    .await
}

#[tauri::command]
pub async fn delete_goal(state: AppState<'_>, input: IdInput) -> CommandResult<()> {
    blocking(unlocked(&state)?, move |services| {
        services
            .goals
            .delete_goal(id(&input.id, GoalId::from_uuid)?)
            .map_err(app_error)
    })
    .await
}
