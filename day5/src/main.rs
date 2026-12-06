use std::{collections::HashSet, fs::File, io::Read};

trait Button {
    fn exec(&self, val: &mut String);
    fn new(def: &str) -> Self
    where
        Self: Sized;
    fn _button_type(&self) -> &str;
    fn _button_definition(&self) -> &str;
}

struct AppendButton {
    _def: String,
    digit: String,
}

struct MultButton {
    _def: String,
    mult: i32,
}

struct DivButton {
    _def: String,
    div: i32,
}

struct ReplaceButton {
    _def: String,
    from: String,
    into: String,
}

struct OctalButton {
    _def: String,
}
struct BackSpaceButton {
    _def: String,
}

impl Button for AppendButton {
    fn exec(&self, val: &mut String) {
        if val == "0" {
            val.clear();
        }
        val.push_str(&self.digit);
    }

    fn new(def: &str) -> Self {
        Self {
            _def: String::from(def.trim()),
            digit: String::from(def.get(1..2).unwrap()),
        }
    }

    fn _button_type(&self) -> &str {
        "Append button"
    }

    fn _button_definition(&self) -> &str {
        self._def.as_str()
    }
}

impl Button for MultButton {
    fn exec(&self, val: &mut String) {
        val.replace_range(
            ..,
            format!("{}", val.parse::<i32>().unwrap() * self.mult).as_str(),
        );
    }

    fn new(def: &str) -> Self {
        Self {
            _def: String::from(def.trim()),
            mult: def.get(2..3).unwrap().parse::<i32>().unwrap(),
        }
    }

    fn _button_type(&self) -> &str {
        "Multiply button"
    }

    fn _button_definition(&self) -> &str {
        self._def.as_str()
    }
}

impl Button for DivButton {
    fn exec(&self, val: &mut String) {
        val.replace_range(
            ..,
            format!("{}", val.parse::<i32>().unwrap() / self.div).as_str(),
        );
    }

    fn new(def: &str) -> Self {
        Self {
            _def: String::from(def.trim()),
            div: def.get(2..3).unwrap().parse::<i32>().unwrap(),
        }
    }

    fn _button_type(&self) -> &str {
        "Divide button"
    }

    fn _button_definition(&self) -> &str {
        self._def.as_str()
    }
}

impl Button for ReplaceButton {
    fn exec(&self, val: &mut String) {
        val.replace_range(.., val.replace(&self.from, &self.into).as_str());
    }

    fn new(def: &str) -> Self {
        Self {
            _def: String::from(def.trim()),
            from: String::from(def.get(1..2).unwrap()),
            into: String::from(def.get(4..5).unwrap()),
        }
    }

    fn _button_type(&self) -> &str {
        "Replace button"
    }

    fn _button_definition(&self) -> &str {
        self._def.as_str()
    }
}

impl Button for OctalButton {
    fn exec(&self, val: &mut String) {
        val.replace_range(.., format!("{:o}", val.parse::<i32>().unwrap()).as_str())
    }

    fn new(def: &str) -> Self {
        Self {
            _def: String::from(def.trim()),
        }
    }

    fn _button_type(&self) -> &str {
        "Octal button"
    }

    fn _button_definition(&self) -> &str {
        self._def.as_str()
    }
}

impl Button for BackSpaceButton {
    fn exec(&self, val: &mut String) {
        if val.len() > 1 {
            val.pop();
        } else {
            val.replace_range(.., "0");
        }
    }

    fn new(def: &str) -> Self {
        Self {
            _def: String::from(def.trim()),
        }
    }

    fn _button_type(&self) -> &str {
        "Backspace Button"
    }

    fn _button_definition(&self) -> &str {
        self._def.as_str()
    }
}

fn create_button(button: &str) -> Box<dyn Button> {
    match button.get(1..2).unwrap() {
        "*" => Box::new(MultButton::new(button)),
        "/" => Box::new(DivButton::new(button)),
        "o" => Box::new(OctalButton::new(button)),
        "b" => Box::new(BackSpaceButton::new(button)),
        _ => match button.get(2..3).unwrap() {
            "-" => Box::new(ReplaceButton::new(button)),
            _ => Box::new(AppendButton::new(button)),
        },
    }
}

fn max_buttons(
    buttons: &Vec<Box<dyn Button>>,
    all_vals: &mut HashSet<i32>,
    val: String,
    depth: i32,
) {
    for button in buttons {
        let mut new_val = val.clone();
        button.exec(&mut new_val);
        all_vals.insert(new_val.parse().unwrap());
        if depth > 1 && new_val != "0" {
            max_buttons(buttons, all_vals, new_val, depth - 1);
        }
    }
}

fn max_digits(
    buttons: &Vec<Box<dyn Button>>,
    all_vals: &mut HashSet<i32>,
    val: String,
    digits: u32,
) {
    for button in buttons {
        let mut new_val = val.clone();
        button.exec(&mut new_val);
        if new_val.len() <= digits as usize && all_vals.insert(new_val.parse().unwrap()) {
            max_digits(buttons, all_vals, new_val, digits);
        }
    }
}

fn main() {
    let mut file = File::open("input").unwrap();
    let mut input = String::new();
    File::read_to_string(&mut file, &mut input).unwrap();

    let buttons: Vec<_> = input.split(' ').map(create_button).collect();

    let mut button_count_vals: HashSet<i32> = HashSet::new();
    let mut digit_count_vals: HashSet<i32> = HashSet::new();

    max_buttons(&buttons, &mut button_count_vals, String::from("0"), 3);
    max_digits(&buttons, &mut digit_count_vals, String::from("0"), 4);

    println!(
        "Sum with 3 buttons: {}",
        button_count_vals.iter().sum::<i32>()
    );
    println!(
        "Sum with max 4 digits: {}",
        digit_count_vals.iter().sum::<i32>()
    )
}
