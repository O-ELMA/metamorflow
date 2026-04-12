use super::{FlowConnector, FlowElementReferenceOrValue, FlowScreenAction, FlowScreenField};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowScreen {
    pub name: String,
    pub label: String,
    pub actions: Option<Vec<FlowScreenAction>>,
    #[serde(rename = "allowBack")]
    pub allow_back: Option<bool>,
    #[serde(rename = "allowFinish")]
    pub allow_finish: Option<bool>,
    #[serde(rename = "allowPause")]
    pub allow_pause: Option<bool>,
    #[serde(rename = "backButtonLabel")]
    pub back_button_label: Option<String>,
    pub connector: Option<FlowConnector>,
    pub fields: Vec<FlowScreenField>,
    #[serde(rename = "helpText")]
    pub help_text: Option<String>,
    #[serde(rename = "nextOrFinishButtonLabel")]
    pub next_or_finish_button_label: Option<String>,
    #[serde(rename = "pauseButtonLabel")]
    pub pause_button_label: Option<String>,
    #[serde(rename = "pausedText")]
    pub paused_text: Option<String>,
    pub rules: Option<String>, // Reserved for future use
    #[serde(rename = "showFooter")]
    pub show_footer: Option<bool>,
    #[serde(rename = "showHeader")]
    pub show_header: Option<bool>,
    #[serde(rename = "stageReference")]
    pub stage_reference: Option<FlowElementReferenceOrValue>,
    #[serde(rename = "styleSettings")]
    pub style_settings: Option<Vec<String>>, // FlowScreenStyleSetting[] - TBD
    pub triggers: Option<Vec<String>>, // FlowScreenTrigger[] - TBD
}
