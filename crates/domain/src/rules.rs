use std::collections::HashMap;

use common::models::rule::{Action, ActionEnum, Condition, Operator, Rule};

pub struct RuleEngine {
    rules: Vec<Rule>,
}

impl RuleEngine {
    pub fn new(rules: Vec<Rule>) -> Self {
        Self { rules }
    }

    pub fn run(&self, vals: &HashMap<String, serde_json::Value>) {
        for rule in &self.rules {
            if evaluate_rule(rule, vals) {
                execute_actions(&rule.then);
            }
        }
    }
}

fn eval_condition(cond: &Condition, vals: &HashMap<String, serde_json::Value>) -> bool {
    match cond {
        Condition::All { conditions } => conditions.iter().all(|c| eval_condition(c, vals)),
        Condition::Any { conditions } => conditions.iter().any(|c| eval_condition(c, vals)),
        Condition::Not { condition } => !eval_condition(condition, vals),
        Condition::Fact {
            fact,
            operator,
            value,
        } => match vals.get(fact) {
            Some(fact_value) => eval_operator(fact_value, operator, value),
            None => false,
        },
    }
}

fn eval_operator(
    left: &serde_json::Value,
    op: &Operator,
    right: &Option<serde_json::Value>,
) -> bool {
    match right {
        Some(right) => match op {
            Operator::Eq => left == right,
            Operator::Neq => left != right,
            Operator::Gt => match (left.as_f64(), right.as_f64()) {
                (Some(l), Some(r)) => l > r,
                _ => false,
            },
            Operator::Lt => match (left.as_f64(), right.as_f64()) {
                (Some(l), Some(r)) => l < r,
                _ => false,
            },
            Operator::Gte => match (left.as_f64(), right.as_f64()) {
                (Some(l), Some(r)) => l >= r,
                _ => false,
            },
            Operator::Lte => match (left.as_f64(), right.as_f64()) {
                (Some(l), Some(r)) => l <= r,
                _ => false,
            },
            Operator::In => right
                .as_array()
                .map(|arr| arr.contains(left))
                .unwrap_or(false),
            Operator::Exists => unreachable!(),
        },
        None => match op {
            Operator::Exists => !left.is_null(),
            _ => unreachable!(),
        },
    }
}

fn evaluate_rule(rule: &Rule, vals: &HashMap<String, serde_json::Value>) -> bool {
    eval_condition(&rule.when, vals)
}

fn execute_actions(actions: &[Action]) {
    for action in actions {
        match action.action {
            ActionEnum::AlertWebNotif => {
                todo!()
            }
        }
    }
}
