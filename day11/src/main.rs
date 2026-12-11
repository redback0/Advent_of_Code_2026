use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader},
};

enum InstrType {
    Positive,
    Negative,
}

enum ConditionType {
    LessThan,
    MoreThan,
}

struct Instr {
    which: InstrType,
    val: i64,
    condition: Option<(i64, ConditionType)>,
}

impl Instr {
    fn execute(&self, acc: i64) -> i64 {
        if let Some((cmp, cond_type)) = &self.condition {
            if !match cond_type {
                ConditionType::LessThan => acc < *cmp,
                ConditionType::MoreThan => acc > *cmp,
            } {
                return acc;
            }
        }
        match self.which {
            InstrType::Positive => acc + self.val,
            InstrType::Negative => self.val - acc,
        }
    }

    fn inverse(&self, acc: i64) -> Vec<i64> {
        let mut ret = vec![];
        let prev = match self.which {
            InstrType::Positive => acc - self.val,
            InstrType::Negative => self.val - acc,
        };
        if let Some((cmp, cond_type)) = &self.condition {
            if !match cond_type {
                ConditionType::LessThan => acc < *cmp,
                ConditionType::MoreThan => acc > *cmp,
            } {
                ret.push(acc);
            }
            if match cond_type {
                ConditionType::LessThan => prev < *cmp,
                ConditionType::MoreThan => prev > *cmp,
            } {
                ret.push(prev);
            }
        } else {
            ret.push(prev);
        }
        ret
    }
}

fn main() {
    let input = File::open("input").unwrap();

    let mut asm: Vec<Instr> = vec![];
    for line_res in BufReader::new(input).lines() {
        let line = line_res.unwrap();
        let args = line.trim().split(' ').collect::<Vec<_>>();

        let (instr_type, val) = match args[3] {
            "+" => (InstrType::Positive, args[4].parse::<i64>().unwrap()),
            "-" => (InstrType::Negative, args[2].parse::<i64>().unwrap()),
            _ => panic!("invalid instruction"),
        };

        let condition = if let Some(ch) = args.get(7) {
            match *ch {
                "<" => Some((args[8].parse::<i64>().unwrap(), ConditionType::LessThan)),
                ">" => Some((args[8].parse::<i64>().unwrap(), ConditionType::MoreThan)),
                _ => panic!("invalid instruction"),
            }
        } else {
            None
        };

        asm.push(Instr {
            which: instr_type,
            val: val,
            condition: condition,
        });
    }

    let forward_id = asm.iter().fold(2026, |acc, instr| instr.execute(acc));

    let backward_ids = asm.iter().rfold(HashSet::from([2026]), |accs, instr| {
        accs.iter()
            .map(|acc| instr.inverse(*acc))
            .flatten()
            .collect()
    });

    println!("forward id: {forward_id}");
    //println!("backward ids: {backward_ids:?}");
    println!("count backward ids: {}", backward_ids.len());
}
