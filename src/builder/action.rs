use crate::parser::AnyValue;

#[derive(PartialEq)]
#[non_exhaustive]
pub enum ArgAction {
    Set,
    SetTrue,
    Count,
    Append,
}

impl ArgAction {
    pub(crate) fn implicit_default(&self) -> Option<AnyValue> {
        match self {
            ArgAction::SetTrue => Some(AnyValue::new(false)),
            ArgAction::Set => None,
            ArgAction::Count => Some(AnyValue::new(0 as u8)),
            ArgAction::Append => None,
        }
    }
}

impl Clone for ArgAction {
    fn clone(&self) -> Self {
        match self {
            Self::Set => Self::Set,
            Self::SetTrue => Self::SetTrue,
            Self::Count => Self::Count,
            Self::Append => Self::Append,
        }
    }
}

impl Copy for ArgAction {}
