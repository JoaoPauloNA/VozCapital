// State for one button test. A pending frame never issues another mutation.
pub enum Sample {
    Preview,
    Final,
}
#[derive(Debug, PartialEq)]
pub enum Step {
    Wait,
    Write,
    Confirmed,
    Stop,
}
impl Sample {
    pub fn next(&mut self, active: bool, pending: bool, ready: bool) -> Step {
        if !active {
            return Step::Stop;
        }
        if pending {
            return Step::Wait;
        }
        match self {
            Self::Preview if ready => {
                *self = Self::Final;
                Step::Write
            }
            Self::Preview => Step::Wait,
            Self::Final => Step::Confirmed,
        }
    }
}

#[derive(Copy, Clone)]
pub enum Outcome {
    Pending,
    Confirmed,
    Rejected,
    Canceled,
}

#[derive(Default)]
pub struct Delivery(Option<String>);

impl Delivery {
    pub fn waiting(&self) -> bool {
        self.0.is_some()
    }

    pub fn sent(&mut self, text: &str, pending: bool) -> bool {
        self.0 = pending.then(|| text.to_owned());
        !pending
    }

    // Only an unconfirmed final needs recovery. Never copy or persist here.
    pub fn resolve(&mut self, outcome: Outcome) -> Option<String> {
        match outcome {
            Outcome::Pending => None,
            Outcome::Confirmed => {
                self.0 = None;
                None
            }
            Outcome::Rejected | Outcome::Canceled => self.0.take(),
        }
    }
}
