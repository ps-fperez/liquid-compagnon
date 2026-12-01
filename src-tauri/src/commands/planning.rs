//! Projets-enveloppes : projets, dépenses prévues et rappels.

use lc_application::projects::{PlannedInput as UseCasePlannedInput, ProjectInput as UseCaseInput};
use lc_domain::{Money, PlannedId, ProjectId};
use lc_shared_dto::*;

use super::{AppState, blocking, unlocked};
use crate::error::{CommandResult, app_error};
use crate::mapping::{self, id, month};

#[tauri::command]
pub async fn list_projects(state: AppState<'_>) -> CommandResult<Vec<ProjectDto>> {
    blocking(unlocked(&state)?, |services| {
        Ok(services
            .projects
            .report()
            .map_err(app_error)?
            .iter()
            .map(mapping::project_dto)
            .collect())
    })
    .await
}

#[tauri::command]
pub async fn save_project(state: AppState<'_>, input: ProjectInput) -> CommandResult<String> {
    blocking(unlocked(&state)?, move |services| {
        let project = UseCaseInput {
            name: input.name,
            target: Money::new(input.target),
            deadline: input.deadline.as_deref().map(month).transpose()?,
            initial: Money::new(input.initial),
        };
        match input.id.as_deref() {
            Some(raw) => {
                let project_id = id(raw, ProjectId::from_uuid)?;
                services
                    .projects
                    .update_project(project_id, project)
                    .map_err(app_error)?;
                Ok(project_id.to_string())
            }
            None => services
                .projects
                .create_project(project)
                .map(|project_id| project_id.to_string())
                .map_err(app_error),
        }
    })
    .await
}

#[tauri::command]
pub async fn archive_project(state: AppState<'_>, input: ProjectArchiveInput) -> CommandResult<()> {
    blocking(unlocked(&state)?, move |services| {
        services
            .projects
            .set_archived(id(&input.id, ProjectId::from_uuid)?, input.archived)
            .map_err(app_error)
    })
    .await
}

#[tauri::command]
pub async fn delete_project(state: AppState<'_>, input: IdInput) -> CommandResult<()> {
    blocking(unlocked(&state)?, move |services| {
        services
            .projects
            .delete_project(id(&input.id, ProjectId::from_uuid)?)
            .map_err(app_error)
    })
    .await
}

#[tauri::command]
pub async fn save_planned(state: AppState<'_>, input: PlannedInput) -> CommandResult<String> {
    blocking(unlocked(&state)?, move |services| {
        services
            .projects
            .save_planned(
                id(&input.project_id, ProjectId::from_uuid)?,
                input
                    .id
                    .as_deref()
                    .map(|raw| id(raw, PlannedId::from_uuid))
                    .transpose()?,
                UseCasePlannedInput {
                    label: input.label,
                    amount: Money::new(input.amount),
                    remind_on: input.remind_on,
                },
            )
            .map(|planned| planned.to_string())
            .map_err(app_error)
    })
    .await
}

#[tauri::command]
pub async fn set_planned_done(state: AppState<'_>, input: PlannedDoneInput) -> CommandResult<()> {
    blocking(unlocked(&state)?, move |services| {
        services
            .projects
            .set_planned_done(
                id(&input.project_id, ProjectId::from_uuid)?,
                id(&input.id, PlannedId::from_uuid)?,
                input.done,
            )
            .map_err(app_error)
    })
    .await
}

#[tauri::command]
pub async fn delete_planned(state: AppState<'_>, input: PlannedRefInput) -> CommandResult<()> {
    blocking(unlocked(&state)?, move |services| {
        services
            .projects
            .delete_planned(
                id(&input.project_id, ProjectId::from_uuid)?,
                id(&input.id, PlannedId::from_uuid)?,
            )
            .map_err(app_error)
    })
    .await
}

/// Dépenses prévues à rappeler sur l'accueil.
#[tauri::command]
pub async fn list_reminders(state: AppState<'_>) -> CommandResult<Vec<ReminderDto>> {
    blocking(unlocked(&state)?, |services| {
        Ok(services
            .projects
            .reminders()
            .map_err(app_error)?
            .iter()
            .map(mapping::reminder_dto)
            .collect())
    })
    .await
}
