use dioxus::{
    hooks::use_signal,
    signals::{Signal, WritableExt},
};

use crate::shared::validator::validator_base::{TValidator, Validator};

#[derive(Clone, PartialEq)]
pub struct ValidatorField<T> {
    validator: Validator<T>,
    pub result: Signal<Option<String>>,
}

impl<T> ValidatorField<T> {
    pub fn new(validator: Validator<T>) -> ValidatorField<T> {
        ValidatorField {
            validator,
            result: use_signal(|| None),
        }
    }

    pub fn validate(&mut self, value: &T) -> bool {
        let result = self.validator.validate(value);
        let error = result.is_some();
        self.result.set(result);
        error
    }
}
