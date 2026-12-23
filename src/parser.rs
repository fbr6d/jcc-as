#[derive(Debug, PartialEq)]
pub struct Line {
    state: LineState,

    label: Vec<Label>,

    statement_type: StatementType,
}

#[derive(Debug, PartialEq)]
pub enum LineState {
    None,
    Instruction,
    Directive,
}

#[derive(Debug, PartialEq)]
pub struct Label {
    name: String,
}

#[derive(Debug, PartialEq)]
pub struct
