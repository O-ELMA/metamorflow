use std::collections::{HashMap, HashSet};
use crate::schema::flow_definition::structs::{Flow, FlowConnector};

#[derive(Debug, Clone, Copy)]
pub enum FlowNodeKind {
    Start,
    ActionCall(usize),
    ApexPluginCall(usize),
    Assignment(usize),
    CollectionProcessor(usize),
    Decision(usize),
    Loop(usize),
    OrchestratedStage(usize),
    RecordCreate(usize),
    RecordDelete(usize),
    RecordLookup(usize),
    RecordRollback(usize),
    RecordUpdate(usize),
    Screen(usize),
    Step(usize),
    Subflow(usize),
    Transform(usize),
    Wait(usize),
}

impl FlowNodeKind {
    pub fn name<'a>(&self, flow: &'a Flow) -> &'a str {
        match self {
            FlowNodeKind::Start => "start",
            FlowNodeKind::ActionCall(i) => &flow.action_calls.as_ref().unwrap()[*i].name,
            FlowNodeKind::ApexPluginCall(i) => &flow.apex_plugin_calls.as_ref().unwrap()[*i].name,
            FlowNodeKind::Assignment(i) => &flow.assignments.as_ref().unwrap()[*i].name,
            FlowNodeKind::CollectionProcessor(i) => {
                &flow.collection_processors.as_ref().unwrap()[*i].name
            }
            FlowNodeKind::Decision(i) => &flow.decisions.as_ref().unwrap()[*i].name,
            FlowNodeKind::Loop(i) => &flow.loops.as_ref().unwrap()[*i].name,
            FlowNodeKind::OrchestratedStage(i) => {
                &flow.orchestrated_stages.as_ref().unwrap()[*i].name
            }
            FlowNodeKind::RecordCreate(i) => &flow.record_creates.as_ref().unwrap()[*i].name,
            FlowNodeKind::RecordDelete(i) => &flow.record_deletes.as_ref().unwrap()[*i].name,
            FlowNodeKind::RecordLookup(i) => &flow.record_lookups.as_ref().unwrap()[*i].name,
            FlowNodeKind::RecordRollback(i) => &flow.record_rollbacks.as_ref().unwrap()[*i].name,
            FlowNodeKind::RecordUpdate(i) => &flow.record_updates.as_ref().unwrap()[*i].name,
            FlowNodeKind::Screen(i) => &flow.screens.as_ref().unwrap()[*i].name,
            FlowNodeKind::Step(i) => &flow.steps.as_ref().unwrap()[*i].name,
            FlowNodeKind::Subflow(i) => &flow.subflows.as_ref().unwrap()[*i].name,
            FlowNodeKind::Transform(i) => &flow.transforms.as_ref().unwrap()[*i].name,
            FlowNodeKind::Wait(i) => &flow.waits.as_ref().unwrap()[*i].name,
        }
    }

    pub fn connector<'a>(&self, flow: &'a Flow) -> Option<&'a FlowConnector> {
        match self {
            FlowNodeKind::Start => Some(&flow.start.connector),
            FlowNodeKind::ActionCall(i) => flow.action_calls.as_ref()?.get(*i)?.connector.as_ref(),
            FlowNodeKind::ApexPluginCall(i) => {
                flow.apex_plugin_calls.as_ref()?.get(*i)?.connector.as_ref()
            }
            FlowNodeKind::Assignment(i) => flow.assignments.as_ref()?.get(*i)?.connector.as_ref(),
            FlowNodeKind::CollectionProcessor(i) => flow
                .collection_processors
                .as_ref()?
                .get(*i)?
                .connector
                .as_ref(),
            FlowNodeKind::Decision(i) => Some(&flow.decisions.as_ref()?.get(*i)?.default_connector),
            FlowNodeKind::Loop(i) => flow.loops.as_ref()?.get(*i)?.next_value_connector.as_ref(),
            FlowNodeKind::OrchestratedStage(i) => flow
                .orchestrated_stages
                .as_ref()?
                .get(*i)?
                .connector
                .as_ref(),
            FlowNodeKind::RecordCreate(i) => {
                flow.record_creates.as_ref()?.get(*i)?.connector.as_ref()
            }
            FlowNodeKind::RecordDelete(i) => {
                flow.record_deletes.as_ref()?.get(*i)?.connector.as_ref()
            }
            FlowNodeKind::RecordLookup(i) => {
                flow.record_lookups.as_ref()?.get(*i)?.connector.as_ref()
            }
            FlowNodeKind::RecordRollback(i) => {
                flow.record_rollbacks.as_ref()?.get(*i)?.connector.as_ref()
            }
            FlowNodeKind::RecordUpdate(i) => {
                flow.record_updates.as_ref()?.get(*i)?.connector.as_ref()
            }
            FlowNodeKind::Screen(i) => flow.screens.as_ref()?.get(*i)?.connector.as_ref(),
            FlowNodeKind::Step(i) => flow.steps.as_ref()?.get(*i)?.connectors.first(),
            FlowNodeKind::Subflow(i) => flow.subflows.as_ref()?.get(*i)?.connector.as_ref(),
            FlowNodeKind::Transform(i) => flow.transforms.as_ref()?.get(*i)?.connector.first(),
            FlowNodeKind::Wait(i) => flow.waits.as_ref()?.get(*i)?.default_connector.as_ref(),
        }
    }

    pub fn connectors<'a>(&self, flow: &'a Flow) -> Vec<&'a FlowConnector> {
        match self {
            FlowNodeKind::Decision(i) => {
                let decision = match flow.decisions.as_ref().and_then(|d| d.get(*i)) {
                    Some(d) => d,
                    None => return vec![],
                };
                let mut connectors = vec![&decision.default_connector];
                for rule in &decision.rules {
                    if let Some(ref connector) = rule.connector {
                        connectors.push(connector);
                    }
                }
                connectors
            }
            _ => self.connector(flow).into_iter().collect(),
        }
    }
}

pub struct ProcessedFlow {
    pub flow: Flow,
    pub node_map: HashMap<String, FlowNodeKind>,
    pub(crate) visited: HashSet<String>,
}

impl ProcessedFlow {
    pub fn start(&mut self) -> &str {
        self.visited.clear();
        &self.flow.start.connector.target_reference
    }

    pub fn next(&mut self, current_name: &str) -> Option<String> {
        let kind = self.node_map.get(current_name)?;
        let connector = kind.connector(&self.flow)?;
        let next_name = connector.target_reference.clone();
        if self.visited.contains(&next_name) {
            return None;
        }
        self.visited.insert(current_name.to_string());
        Some(next_name)
    }

    pub fn get_kind(&self, name: &str) -> Option<FlowNodeKind> {
        self.node_map.get(name).copied()
    }

    pub fn is_terminal(&self, name: &str) -> bool {
        match self.node_map.get(name) {
            Some(kind) => kind.connector(&self.flow).is_none(),
            None => true,
        }
    }

    pub fn next_all(&mut self, current_name: &str) -> Vec<String> {
        let kind = match self.node_map.get(current_name) {
            Some(k) => *k,
            None => return vec![],
        };

        let connectors = kind.connectors(&self.flow);
        let mut targets = Vec::new();

        for connector in connectors {
            let next_name = connector.target_reference.clone();
            if !self.visited.contains(&next_name) {
                targets.push(next_name);
            }
        }

        self.visited.insert(current_name.to_string());
        targets
    }

    pub fn is_branching(&self, name: &str) -> bool {
        match self.node_map.get(name) {
            Some(FlowNodeKind::Decision(i)) => {
                if let Some(decision) = self.flow.decisions.as_ref().and_then(|d| d.get(*i)) {
                    let rule_connector_count = decision
                        .rules
                        .iter()
                        .filter(|r| r.connector.is_some())
                        .count();
                    rule_connector_count > 0
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    pub fn get_decision_branches(&self, decision_name: &str) -> Vec<(String, String, bool)> {
        match self.node_map.get(decision_name) {
            Some(FlowNodeKind::Decision(i)) => {
                let decision = match self.flow.decisions.as_ref().and_then(|d| d.get(*i)) {
                    Some(d) => d,
                    None => return vec![],
                };

                let mut branches = Vec::new();

                for rule in &decision.rules {
                    let target = rule
                        .connector
                        .as_ref()
                        .map(|c| c.target_reference.clone())
                        .unwrap_or_default();
                    branches.push((rule.name.clone(), target, false));
                }

                branches.push((
                    decision.default_connector_label.clone(),
                    decision.default_connector.target_reference.clone(),
                    true,
                ));

                branches
            }
            _ => vec![],
        }
    }
}
