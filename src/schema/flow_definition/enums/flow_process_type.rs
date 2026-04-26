use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone)]
pub enum FlowProcessType {
    ActionableEventManagementFlow,
    ActionCadenceAutolaunchedFlow,
    ActionCadenceStepFlow,
    ActivityObjectMatchingFlow,
    Appointments,
    ApprovalWorkflow,
    AutoLaunchedFlow,
    CheckoutFlow,
    ContactRequestFlow,
    CustomerLifecycle,
    CustomEvent,
    DataCaptureFlow,
    DcvrFrameworkDataCaptureFlow,
    EvaluationFlow,
    FieldServiceMobile,
    FieldServiceWeb,
    Flow,
    FSCLending,
    IdentityUserRegistrationFlow,
    IndicatorResultFlow,
    IndividualObjectLinkingFlow,
    InvocableProcess,
    Journey,
    LoginFlow,
    LoyaltyManagementFlow,
    Orchestrator,
    PromptFlow,
    RecommendationStrategy,
    RoutingFlow,
    Survey,
    SurveyEnrich,
    Workflow,
    // Reserved for future or internal use
    ActionPlan,
    AppProcess,
    CartAsyncFlow,
    DigitalForm,
    JourneyBuilderIntegration,
    ManagedContentFlow,
    OrchestrationFlow,
    SalesEntryExperienceFlow,
    TransactionSecurityFlow,
    UserProvisioningFlow,
}

impl Serialize for FlowProcessType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::ActionableEventManagementFlow => "ActionableEventManagementFlow",
            Self::ActionCadenceAutolaunchedFlow => "ActionCadenceAutolaunchedFlow",
            Self::ActionCadenceStepFlow => "ActionCadenceStepFlow",
            Self::ActivityObjectMatchingFlow => "ActivityObjectMatchingFlow",
            Self::Appointments => "Appointments",
            Self::ApprovalWorkflow => "ApprovalWorkflow",
            Self::AutoLaunchedFlow => "AutoLaunchedFlow",
            Self::CheckoutFlow => "CheckoutFlow",
            Self::ContactRequestFlow => "ContactRequestFlow",
            Self::CustomerLifecycle => "CustomerLifecycle",
            Self::CustomEvent => "CustomEvent",
            Self::DataCaptureFlow => "DataCaptureFlow",
            Self::DcvrFrameworkDataCaptureFlow => "DcvrFrameworkDataCaptureFlow",
            Self::EvaluationFlow => "EvaluationFlow",
            Self::FieldServiceMobile => "FieldServiceMobile",
            Self::FieldServiceWeb => "FieldServiceWeb",
            Self::Flow => "Flow",
            Self::FSCLending => "FSCLending",
            Self::IdentityUserRegistrationFlow => "IdentityUserRegistrationFlow",
            Self::IndicatorResultFlow => "IndicatorResultFlow",
            Self::IndividualObjectLinkingFlow => "IndividualObjectLinkingFlow",
            Self::InvocableProcess => "InvocableProcess",
            Self::Journey => "Journey",
            Self::LoginFlow => "LoginFlow",
            Self::LoyaltyManagementFlow => "LoyaltyManagementFlow",
            Self::Orchestrator => "Orchestrator",
            Self::PromptFlow => "PromptFlow",
            Self::RecommendationStrategy => "RecommendationStrategy",
            Self::RoutingFlow => "RoutingFlow",
            Self::Survey => "Survey",
            Self::SurveyEnrich => "SurveyEnrich",
            Self::Workflow => "Workflow",
            // Reserved for future or internal use
            Self::ActionPlan => "ActionPlan",
            Self::AppProcess => "AppProcess",
            Self::CartAsyncFlow => "CartAsyncFlow",
            Self::DigitalForm => "DigitalForm",
            Self::JourneyBuilderIntegration => "JourneyBuilderIntegration",
            Self::ManagedContentFlow => "ManagedContentFlow",
            Self::OrchestrationFlow => "OrchestrationFlow",
            Self::SalesEntryExperienceFlow => "SalesEntryExperienceFlow",
            Self::TransactionSecurityFlow => "TransactionSecurityFlow",
            Self::UserProvisioningFlow => "UserProvisioningFlow",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowProcessType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "ActionableEventManagementFlow" => Ok(Self::ActionableEventManagementFlow),
            "ActionCadenceAutolaunchedFlow" => Ok(Self::ActionCadenceAutolaunchedFlow),
            "ActionCadenceStepFlow" => Ok(Self::ActionCadenceStepFlow),
            "ActivityObjectMatchingFlow" => Ok(Self::ActivityObjectMatchingFlow),
            "Appointments" => Ok(Self::Appointments),
            "ApprovalWorkflow" => Ok(Self::ApprovalWorkflow),
            "AutoLaunchedFlow" => Ok(Self::AutoLaunchedFlow),
            "CheckoutFlow" => Ok(Self::CheckoutFlow),
            "ContactRequestFlow" => Ok(Self::ContactRequestFlow),
            "CustomerLifecycle" => Ok(Self::CustomerLifecycle),
            "CustomEvent" => Ok(Self::CustomEvent),
            "DataCaptureFlow" => Ok(Self::DataCaptureFlow),
            "DcvrFrameworkDataCaptureFlow" => Ok(Self::DcvrFrameworkDataCaptureFlow),
            "EvaluationFlow" => Ok(Self::EvaluationFlow),
            "FieldServiceMobile" => Ok(Self::FieldServiceMobile),
            "FieldServiceWeb" => Ok(Self::FieldServiceWeb),
            "Flow" => Ok(Self::Flow),
            "FSCLending" => Ok(Self::FSCLending),
            "IdentityUserRegistrationFlow" => Ok(Self::IdentityUserRegistrationFlow),
            "IndicatorResultFlow" => Ok(Self::IndicatorResultFlow),
            "IndividualObjectLinkingFlow" => Ok(Self::IndividualObjectLinkingFlow),
            "InvocableProcess" => Ok(Self::InvocableProcess),
            "Journey" => Ok(Self::Journey),
            "LoginFlow" => Ok(Self::LoginFlow),
            "LoyaltyManagementFlow" => Ok(Self::LoyaltyManagementFlow),
            "Orchestrator" => Ok(Self::Orchestrator),
            "PromptFlow" => Ok(Self::PromptFlow),
            "RecommendationStrategy" => Ok(Self::RecommendationStrategy),
            "RoutingFlow" => Ok(Self::RoutingFlow),
            "Survey" => Ok(Self::Survey),
            "SurveyEnrich" => Ok(Self::SurveyEnrich),
            "Workflow" => Ok(Self::Workflow),
            // Reserved for future or internal use
            "ActionPlan" => Ok(Self::ActionPlan),
            "AppProcess" => Ok(Self::AppProcess),
            "CartAsyncFlow" => Ok(Self::CartAsyncFlow),
            "DigitalForm" => Ok(Self::DigitalForm),
            "JourneyBuilderIntegration" => Ok(Self::JourneyBuilderIntegration),
            "ManagedContentFlow" => Ok(Self::ManagedContentFlow),
            "OrchestrationFlow" => Ok(Self::OrchestrationFlow),
            "SalesEntryExperienceFlow" => Ok(Self::SalesEntryExperienceFlow),
            "TransactionSecurityFlow" => Ok(Self::TransactionSecurityFlow),
            "UserProvisioningFlow" => Ok(Self::UserProvisioningFlow),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowProcessType variant: {}",
                other
            ))),
        }
    }
}

impl FlowProcessType {
    pub fn is_convertable(self: &Self) -> bool {
        matches!(self, FlowProcessType::Flow) || matches!(self, FlowProcessType::AutoLaunchedFlow)
    }
}
