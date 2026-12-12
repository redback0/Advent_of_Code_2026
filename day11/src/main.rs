use std::{
    fs::File,
    io::{BufRead, BufReader},
    range::RangeInclusive,
};

#[derive(Debug)]
enum InstrType {
    Positive,
    Negative,
}

#[derive(Debug)]
enum ConditionType {
    LessThan,
    MoreThan,
}

#[derive(Debug)]
struct Instr {
    _line: String,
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

    fn _revert(&self, acc: i64) -> Vec<i64> {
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

    fn revert_range(&self, acc_range: RangeInclusive<i64>) -> Vec<RangeInclusive<i64>> {
        let prev = match self.which {
            InstrType::Positive => {
                RangeInclusive::from(acc_range.start - self.val..=acc_range.last - self.val)
            }
            InstrType::Negative => {
                RangeInclusive::from(self.val - acc_range.last..=self.val - acc_range.start)
            }
        };
        let mut ret = vec![];
        if let Some((cmp, cond_type)) = &self.condition {
            match cond_type {
                ConditionType::LessThan => {
                    if !(acc_range.last < *cmp) {
                        ret.push((acc_range.start.max(*cmp)..=acc_range.last).into());
                    }
                    if prev.start < *cmp {
                        ret.push((prev.start..=prev.last.min(*cmp - 1)).into());
                    }
                }
                ConditionType::MoreThan => {
                    if !(acc_range.start > *cmp) {
                        ret.push((acc_range.start..=acc_range.last.min(*cmp)).into());
                    }
                    if prev.last > *cmp {
                        ret.push((prev.start.max(*cmp + 1)..=prev.last).into());
                    }
                }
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
            _line: line,
            which: instr_type,
            val: val,
            condition: condition,
        });
    }

    let forward_id = asm.iter().fold(2026, |acc, instr| instr.execute(acc));

    let backward_id_ranges = asm.iter().rfold(
        vec![RangeInclusive::from(2026..=2026)],
        |acc_ranges, instr| {
            let mut new_ranges = acc_ranges
                .iter()
                .map(|acc_range| instr.revert_range(*acc_range))
                .flatten()
                .collect::<Vec<_>>();
            new_ranges.sort_by(|a, b| {
                if a.start == b.start {
                    b.last.cmp(&b.last)
                } else {
                    a.start.cmp(&b.start)
                }
            });
            if new_ranges.len() == 0 {
                panic!("FAILED");
            }
            for i in (0..new_ranges.len() - 1).rev() {
                if new_ranges[i].last + 1 >= new_ranges[i + 1].start {
                    new_ranges[i].last = new_ranges[i + 1].last;
                    new_ranges.remove(i + 1);
                }
            }
            new_ranges
        },
    );

    println!("forward id: {forward_id}");
    println!(
        "count backward ids: {}",
        backward_id_ranges
            .iter()
            .fold(0, |acc, range| acc + range.last + 1 - range.start)
    );
}
