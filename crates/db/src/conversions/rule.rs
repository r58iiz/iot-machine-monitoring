use crate::models::rule::RuleRow;
use common::{error::AppError, models::rule::Rule};

impl TryFrom<RuleRow> for Rule {
    type Error = AppError;

    fn try_from(value: RuleRow) -> Result<Self, Self::Error> {
        Ok(value.rule.0)
    }
}
