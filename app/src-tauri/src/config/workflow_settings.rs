//! The settings' steps and workflows.

use serde::{Deserialize, Serialize};

use crate::external_app::ExternalApp;
use crate::workflow::{self, SHIPPED_WORKFLOW, Step, Workflow};

/// The steps workflows are made from, the workflows, and which one is the default. Each part
/// left out of the settings file is the shipped one, so a settings file from before there were
/// workflows (or newproject's) gets the shipped steps and workflow. Once saved, they're the
/// user's: the shipped ones aren't special any more.
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct WorkflowSettings {
    #[serde(default = "workflow::shipped_steps")]
    steps: Vec<Step>,
    #[serde(default = "workflow::shipped_workflows")]
    workflows: Vec<Workflow>,
    /// A workflow's id, or None for no default. Written as null, not left out, so "no
    /// default" isn't read back as the shipped one.
    #[serde(default = "shipped_default")]
    default_workflow: Option<String>,
}

impl Default for WorkflowSettings {
    /// The shipped steps and workflow, the default.
    fn default() -> WorkflowSettings {
        WorkflowSettings {
            steps: workflow::shipped_steps(),
            workflows: workflow::shipped_workflows(),
            default_workflow: shipped_default(),
        }
    }
}

impl WorkflowSettings {
    /// The step with this id. Fails if the settings don't have it.
    pub fn step(&self, id: &str) -> Result<&Step, String> {
        self.steps
            .iter()
            .find(|step| step.id == id)
            .ok_or(format!("The settings have no step `{id}`."))
    }

    /// Copies of the steps with these ids, in the order given. Fails if one isn't in the
    /// settings or is given twice: a project can't have a step twice.
    pub fn steps_by_id(&self, ids: &[String]) -> Result<Vec<Step>, String> {
        let mut found: Vec<Step> = Vec::new();
        for id in ids {
            let step = self.step(id)?;
            if found.iter().any(|other| &other.id == id) {
                return Err(format!("The step {} is listed twice.", step.name));
            }
            found.push(step.clone());
        }
        Ok(found)
    }

    /// Checks the settings before they're saved, with a message for the user if they won't
    /// do. `apps` are the apps a step may use.
    pub fn check(&self, apps: &[ExternalApp]) -> Result<(), String> {
        let shipped = workflow::shipped_steps();
        for (i, step) in self.steps.iter().enumerate() {
            let name = step.name.trim();
            if step.id.is_empty() {
                return Err("A step has no id.".to_string());
            }
            if name.is_empty() {
                return Err("A step has no name.".to_string());
            }
            if let Some(app) = &step.app
                && !apps.iter().any(|known| &known.id == app)
            {
                return Err(format!("The step {name} uses an unknown app: {app}"));
            }
            // A released step keeps its name, so it means the same in every project
            if let Some(shipped) = shipped.iter().find(|s| s.id == step.id)
                && shipped.name != name
            {
                return Err(format!(
                    "{} is a released step: its name can't be changed.",
                    shipped.name
                ));
            }
            let before = &self.steps[..i];
            if before.iter().any(|other| other.id == step.id) {
                return Err(format!("Two steps have the id `{}`.", step.id));
            }
            if before.iter().any(|other| same_name(&other.name, name)) {
                return Err(format!("There are two steps named {name}."));
            }
        }
        for (i, workflow) in self.workflows.iter().enumerate() {
            let name = workflow.name.trim();
            if workflow.id.is_empty() {
                return Err("A workflow has no id.".to_string());
            }
            if name.is_empty() {
                return Err("A workflow has no name.".to_string());
            }
            let before = &self.workflows[..i];
            if before.iter().any(|other| other.id == workflow.id) {
                return Err(format!("Two workflows have the id `{}`.", workflow.id));
            }
            if before.iter().any(|other| same_name(&other.name, name)) {
                return Err(format!("There are two workflows named {name}."));
            }
            for (j, id) in workflow.steps.iter().enumerate() {
                let Some(step) = self.steps.iter().find(|step| &step.id == id) else {
                    return Err(format!(
                        "The workflow {name} lists an unknown step: `{id}`."
                    ));
                };
                // A project can't have a step twice, so neither can a workflow
                if workflow.steps[..j].contains(id) {
                    return Err(format!("The workflow {name} lists {} twice.", step.name));
                }
            }
        }
        if let Some(id) = &self.default_workflow {
            if !self.workflows.iter().any(|workflow| &workflow.id == id) {
                return Err(format!("The default workflow `{id}` doesn't exist."));
            }
        }
        Ok(())
    }
}

/// The shipped workflow, as the default.
fn shipped_default() -> Option<String> {
    Some(SHIPPED_WORKFLOW.to_string())
}

/// Whether two names are the same apart from case and spaces around them.
fn same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

#[cfg(test)]
#[path = "../tests/workflow_settings.rs"]
mod tests;
