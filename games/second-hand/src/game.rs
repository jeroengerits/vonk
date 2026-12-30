#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Title,
    Orders,
    Bench,
    Receipt,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Enter,
    Left,
    Right,
    Inspect,
    Tool,
    Repair,
    Slower,
    Faster,
    Return,
}

pub struct Part {
    pub name: &'static str,
    pub lesson: &'static str,
    pub finding: &'static str,
    pub service: &'static str,
}

pub const PARTS: [Part; 4] = [
    Part {
        name: "MAINSPRING",
        lesson: "Winding coils the spring inside the\nbarrel. As it unwinds, the barrel\nturns the first wheel of the train.",
        finding: "Broken coil. No stored torque.",
        service: "Replace mainspring",
    },
    Part {
        name: "GEAR TRAIN",
        lesson: "Wheels drive smaller pinions to\nincrease speed. The fourth wheel\ncan carry the seconds hand.",
        finding: "Dry grit binds a wheel pivot.",
        service: "Clean and oil pivots",
    },
    Part {
        name: "ESCAPEMENT",
        lesson: "The fork locks and releases escape\nwheel teeth with each swing. It\npasses an impulse to the balance.",
        finding: "Loose pallet jewel blocks release.",
        service: "Reset pallet jewel",
    },
    Part {
        name: "BALANCE",
        lesson: "A hairspring pulls the balance back.\nShorten its active length to run\nfaster. Lengthen it to slow down.",
        finding: "Tangled hairspring stops the swing.",
        service: "Free hairspring",
    },
];

pub struct Order {
    pub customer: &'static str,
    pub clue: &'static str,
    faults: [bool; 4],
    rate: i32,
}

pub const ORDERS: [Order; 5] = [
    Order {
        customer: "ADA / POCKET WATCH",
        clue: "The crown turns without resistance.",
        faults: [true, false, false, false],
        rate: 5,
    },
    Order {
        customer: "LEO / FIELD WATCH",
        clue: "It stopped after a dusty trek.",
        faults: [false, true, false, false],
        rate: -10,
    },
    Order {
        customer: "MIRA / DRESS WATCH",
        clue: "A knock silenced the tick.",
        faults: [false, false, true, false],
        rate: 10,
    },
    Order {
        customer: "SOL / PILOT WATCH",
        clue: "The little spiral looks twisted.",
        faults: [false, false, false, true],
        rate: -15,
    },
    Order {
        customer: "JUNE / FAMILY HEIRLOOM",
        clue: "Grit in the case. Fork looks loose.",
        faults: [false, true, true, false],
        rate: 10,
    },
];

#[derive(Default)]
pub struct Shop {
    pub phase: Phase,
    pub day: usize,
    pub cash: i32,
    pub served: usize,
    pub rush: bool,
    pub turns: i32,
    pub part: usize,
    pub tool: usize,
    pub rate: i32,
    pub inspected: [bool; 4],
    faults: [bool; 4],
    pub note: &'static str,
    pub paid: i32,
    pub spent: i32,
}

impl Shop {
    pub fn new() -> Self {
        Self {
            cash: 40,
            ..Self::default()
        }
    }

    pub fn fee(&self) -> i32 {
        if self.rush { 70 } else { 48 }
    }

    pub fn deadline(&self) -> i32 {
        if self.rush {
            [4, 4, 4, 5, 6][self.day]
        } else {
            8
        }
    }

    pub fn running(&self) -> bool {
        !self.faults.contains(&true)
    }

    pub fn diagnosis(&self) -> &'static str {
        if !self.inspected[self.part] {
            "SPACE   Inspect this part"
        } else if self.faults[self.part] {
            PARTS[self.part].finding
        } else {
            "Clear. No service needed."
        }
    }

    fn settle(&mut self, delivered: bool) {
        self.paid = if delivered { self.fee() } else { 0 };
        self.served += usize::from(delivered);
        self.cash += self.paid - 20;
        self.phase = Phase::Receipt;
    }

    pub fn act(&mut self, action: Action) {
        use Action::*;
        match (self.phase, action) {
            (Phase::Title, Enter) => self.phase = Phase::Orders,
            (Phase::Orders, Left | Right) => self.rush = !self.rush,
            (Phase::Orders, Enter) => {
                let order = &ORDERS[self.day];
                self.phase = Phase::Bench;
                self.turns = self.deadline();
                self.faults = order.faults;
                self.rate = order.rate;
                self.inspected = [false; 4];
                self.part = 0;
                self.tool = 0;
                self.spent = 0;
                self.note = "Find the fault. Each check costs 1 turn.";
            }
            (Phase::Bench, _) => self.work(action),
            (Phase::Receipt, Enter) => {
                if self.cash < 10 {
                    self.phase = Phase::Lost;
                } else if self.day + 1 == ORDERS.len() {
                    self.phase = if self.cash >= 150 {
                        Phase::Won
                    } else {
                        Phase::Lost
                    };
                } else {
                    self.day += 1;
                    self.rush = false;
                    self.faults = [false; 4];
                    self.phase = Phase::Orders;
                }
            }
            (Phase::Won | Phase::Lost, Enter) => *self = Self::new(),
            _ => {}
        }
    }

    fn work(&mut self, action: Action) {
        use Action::*;
        match action {
            Left => self.part = (self.part + 3) % 4,
            Right => self.part = (self.part + 1) % 4,
            Tool => self.tool = (self.tool + 1) % 4,
            Return => self.settle(false),
            Enter if self.running() && self.rate == 0 => self.settle(true),
            Enter => self.note = "Deliver only when running at 0 s/day.",
            Inspect if self.inspected[self.part] => self.note = "Already checked. No turn spent.",
            Inspect => {
                self.inspected[self.part] = true;
                self.turns -= 1;
                self.note = if self.faults[self.part] {
                    "Match the service to the fault."
                } else {
                    "Try another part."
                };
            }
            Repair if !self.inspected[self.part] => self.note = "Inspect before servicing.",
            Repair if !self.faults[self.part] => self.note = "Healthy part. Keep your supplies.",
            Repair if self.cash < 10 => self.note = "Out of funds. L returns the watch.",
            Repair => {
                self.turns -= 1;
                if self.tool == self.part {
                    self.cash -= 10;
                    self.spent += 10;
                    self.faults[self.part] = false;
                    self.note = if self.running() {
                        "Running! Adjust rate to 0 s/day."
                    } else {
                        "Still stopped. Find another fault."
                    };
                } else {
                    self.note = "Wrong service. Lost one turn.";
                }
            }
            Faster | Slower if !self.running() => self.note = "Restore the tick before regulating.",
            Faster | Slower => {
                self.turns -= 1;
                self.rate += if action == Faster { 5 } else { -5 };
                self.note = if self.rate == 0 {
                    "On time. ENTER to deliver."
                } else if action == Faster {
                    "Shorter active spring. Faster beat."
                } else {
                    "Longer active spring. Slower beat."
                };
            }
        }
        if self.phase == Phase::Bench && self.turns == 0 {
            self.settle(self.running() && self.rate == 0);
        }
    }
}
