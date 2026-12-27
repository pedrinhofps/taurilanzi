use serde::Serialize;

use crate::engine::CommandError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    NotFound,
    Invalid,
    Conflict,
    /// The engine is starting or has stopped.
    Unavailable,
    Failed,
}

/// What every command rejects with.
#[derive(Debug, Clone, Serialize, specta::Type)]
pub struct IpcError {
    pub kind: ErrorKind,
    pub message: String,
}

impl IpcError {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

impl From<CommandError> for IpcError {
    fn from(err: CommandError) -> Self {
        Self::new(kind_of(&err), explain(&err))
    }
}

/// What went wrong, in the app's language, for the window to show as it is. The engine's own
/// messages stay in English for the logs and the MCP server.
fn explain(err: &CommandError) -> String {
    match err {
        CommandError::InvalidKey(key) => trf!("errors.invalidKey", key = key + 1),
        CommandError::NoActiveProfile => tr!("errors.noActiveProfile").into(),
        CommandError::UnknownDevice(_) => tr!("errors.unknownDevice").into(),
        CommandError::OtherDevice => tr!("errors.otherDevice").into(),
        CommandError::DeviceConnected => tr!("errors.deviceConnected").into(),
        CommandError::LastDevice => tr!("errors.lastDevice").into(),
        CommandError::UnknownProfile(_) => tr!("errors.unknownProfile").into(),
        CommandError::UnknownPage(_) => tr!("errors.unknownPage").into(),
        CommandError::DeleteHome => tr!("errors.deleteHome").into(),
        CommandError::InvalidActions(reason) => action_reason(reason).into(),
        CommandError::Invalid(reason) => {
            log::debug!("invalid configuration: {reason}");
            tr!("errors.invalidDetails").into()
        }
        CommandError::Save(reason) => {
            log::warn!("could not save the configuration: {reason}");
            if reason.kind() == std::io::ErrorKind::PermissionDenied {
                tr!("errors.savePermission").into()
            } else {
                tr!("errors.saveUnavailable").into()
            }
        }
        CommandError::Render(reason) => {
            log::warn!("could not draw the key: {reason}");
            tr!("errors.renderFailed").into()
        }
        CommandError::EngineStopped => tr!("errors.engineStopped").into(),
        CommandError::LastProfile => tr!("errors.lastProfile").into(),
        CommandError::OnlyProfile => tr!("errors.onlyProfile").into(),
        CommandError::AppAlreadyLinked { app, profile } => {
            trf!("errors.appAlreadyLinked", app = app, profile = profile)
        }
        CommandError::UnknownApp => tr!("errors.unknownApp").into(),
        CommandError::IdTaken(_) => tr!("errors.idTaken").into(),
        CommandError::UnknownPlacement(_) => tr!("errors.unknownPlacement").into(),
        CommandError::Change { at, error } => {
            trf!("errors.change", at = at + 1, reason = explain(error))
        }
    }
}

// The validator keeps its English reasons for logs and MCP. Localize them at the UI boundary.
fn action_reason(reason: &str) -> &'static str {
    match reason {
        "the plugin does not support this control" => tr!("errors.action.pluginController"),
        "a key can hold one plugin action at most" => tr!("errors.action.pluginOnce"),
        "a key of a plugin cannot have two states: the plugin draws it" => {
            tr!("errors.action.pluginSecondState")
        }
        "a key with two states cannot have gestures" => tr!("errors.action.twoStatesGestures"),
        "buttons only have press actions" => tr!("errors.action.buttonInputs"),
        "physical controls do not accept double press actions" => {
            tr!("errors.action.controlDouble")
        }
        "physical controls can only preview a press" => tr!("errors.action.controlPreview"),
        "only a simple press can lead to a page of the canvas" => tr!("errors.action.pressPage"),
        "a plugin action only goes in the list of a simple press" => {
            tr!("errors.action.pluginPress")
        }
        "an event can hold one plugin action at most" => tr!("errors.action.pluginEvent"),
        "a key can only move the dock once" => tr!("errors.action.navigateOnce"),
        "a key cannot lead to its own page" => tr!("errors.action.samePage"),
        "choose what to open or close" => tr!("errors.action.openClose"),
        "write the text" => tr!("errors.action.writeText"),
        "record the shortcut" => tr!("errors.action.recordShortcut"),
        "a wait can be at most a minute" => tr!("errors.action.wait"),
        "the volume goes up to 100" => tr!("errors.action.volume"),
        "a random action needs actions to pick from" => tr!("errors.action.randomEmpty"),
        "a random action cannot move the dock or hold another one" => {
            tr!("errors.action.randomNested")
        }
        "choose the OBS server" => tr!("errors.action.chooseServer"),
        "choose the Home Assistant server" => tr!("errors.action.chooseServer"),
        "that is not the id of a plugin action" => tr!("errors.action.invalidPlugin"),
        "a server cannot change its kind" => tr!("errors.action.serverKind"),
        "the address must start with http:// or https://" => tr!("errors.action.url"),
        "a header name has spaces or symbols it cannot have" => tr!("errors.action.header"),
        "a header value cannot span several lines" => tr!("errors.action.headerValue"),
        "the time limit goes from 1 to 120 seconds" => tr!("errors.action.timeout"),
        "the body is not valid JSON" => tr!("errors.action.json"),
        "say what type of text the body is" => tr!("errors.action.bodyType"),
        "every form field needs a name" => tr!("errors.action.fieldName"),
        "choose the transition" => tr!("errors.action.transition"),
        "a transition lasts between 50 ms and 20 s" => tr!("errors.action.duration"),
        "choose the scene collection" => tr!("errors.action.sceneCollection"),
        "choose the OBS profile" => tr!("errors.action.obsProfile"),
        "choose the scene" => tr!("errors.action.scene"),
        "choose the scene and the source" => tr!("errors.action.sceneSource"),
        "choose the source and the filter" => tr!("errors.action.sourceFilter"),
        "choose the source" => tr!("errors.action.source"),
        "a volume step goes from 1 to 30 dB" => tr!("errors.action.volumeStep"),
        "choose the entity" => tr!("errors.action.entity"),
        "a step cannot be zero" => tr!("errors.action.step"),
        "write the value" => tr!("errors.action.value"),
        "that value is out of range" => tr!("errors.action.range"),
        "choose the option" => tr!("errors.action.option"),
        "choose the action" => tr!("errors.action.action"),
        "the fields of an action go in an object" => tr!("errors.action.fields"),
        "write what to say" => tr!("errors.action.phrase"),
        "name the event, without spaces" => tr!("errors.action.event"),
        "the data of an event goes in an object" => tr!("errors.action.eventData"),
        "name the server" => tr!("errors.action.serverName"),
        "write the address of Home Assistant" => tr!("errors.action.hassAddress"),
        _ => {
            log::debug!("unmapped action validation: {reason}");
            tr!("errors.invalidDetails")
        }
    }
}

fn kind_of(err: &CommandError) -> ErrorKind {
    match err {
        CommandError::InvalidKey(_)
        | CommandError::UnknownProfile(_)
        | CommandError::UnknownPage(_)
        | CommandError::UnknownDevice(_)
        | CommandError::UnknownPlacement(_) => ErrorKind::NotFound,
        CommandError::NoActiveProfile | CommandError::DeleteHome => ErrorKind::Conflict,
        CommandError::LastProfile
        | CommandError::OnlyProfile
        | CommandError::LastDevice
        | CommandError::DeviceConnected
        | CommandError::OtherDevice
        | CommandError::AppAlreadyLinked { .. }
        | CommandError::IdTaken(_) => ErrorKind::Conflict,
        CommandError::UnknownApp => ErrorKind::Invalid,
        CommandError::InvalidActions(_) | CommandError::Invalid(_) => ErrorKind::Invalid,
        CommandError::EngineStopped => ErrorKind::Unavailable,
        CommandError::Save(_) | CommandError::Render(_) => ErrorKind::Failed,
        CommandError::Change { error, .. } => kind_of(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_is_told_why_in_its_language() {
        let refused = IpcError::from(CommandError::OnlyProfile);
        assert!(matches!(refused.kind, ErrorKind::Conflict));
        assert!(refused.message.contains("cópialo"), "{}", refused.message);

        let within = IpcError::from(CommandError::Change {
            at: 1,
            error: Box::new(CommandError::DeleteHome),
        });
        assert_eq!(
            within.message,
            "Cambio 2: La página de inicio no se puede eliminar."
        );
        assert_eq!(
            CommandError::DeleteHome.to_string(),
            "the home page cannot be deleted",
            "the engine's own message stays in English for MCP"
        );
    }
}
