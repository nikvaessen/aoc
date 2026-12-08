use std::{fs, io};

struct Permutator {
    seq_length: usize,
    vocabulary: Vec<char>,

    _counter: Vec<usize>,
}

impl Permutator {
    fn new(seq_length: usize, vocabulary: Vec<char>) -> Permutator {
        Permutator {
            seq_length: seq_length,
            vocabulary: vocabulary,
            _counter: Vec::new(),
        }
    }

    // Checks if the counter is a new state
    fn _is_initial(&self) -> bool {
        self._counter.len() == 0
    }

    // Checks if we can increment
    fn _is_final(&self) -> bool {
        self._counter.len() == self.seq_length
            && self
                ._counter
                .iter()
                .all(|x| *x == self.vocabulary.len() - 1)
    }

    // Get the value represented by the current counter
    fn _value(&self) -> String {
        let mut p: String = String::new();

        for idx in self._counter.iter() {
            p.push(self.vocabulary[*idx])
        }

        p
    }

    // Increment the permutation by one step.
    // no-op if is_final() is true
    fn _increment(&mut self) {
        // first check if all values are max
        let maxxed = self
            ._counter
            .iter()
            .all(|x| *x == self.vocabulary.len() - 1);

        if maxxed {
            // if so, we need to reset to all 0 and add a new value
            self._zero_out_from_idx(0);
            self._counter.push(0);
        } else {
            // find the right-most value which can be increased
            let mut swap_idx = self._counter.len();

            for (current_idx, idx) in self._counter.iter_mut().enumerate().rev() {
                if *idx < self.vocabulary.len() - 1 {
                    *idx += 1;
                    swap_idx = current_idx;
                    break;
                }
            }

            // for all values to the right of the swap idx, we need to reset to 0
            self._zero_out_from_idx(swap_idx + 1);
        }
    }

    // overwrite the _counter with 0 starting from the given idx
    fn _zero_out_from_idx(&mut self, idx: usize) {
        for idx in self._counter.iter_mut().skip(idx) {
            *idx = 0
        }
    }
}

fn validate_completion(candidate: &Vec<char>, line: &Vec<char>) -> bool {
    let num_repeat = (line.len() / candidate.len()) + 1;
    let full: Vec<char> = candidate
        .repeat(num_repeat)
        .iter()
        .copied()
        .take(line.len())
        .collect();

    full.iter()
        .zip(line)
        .all(|(c, actual)| *actual == '?' || actual == c)
}

impl Iterator for Permutator {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        if self._is_final() {
            return None;
        }

        self._increment();
        Some(self._value())
    }
}

fn parse_arguments() -> (String, bool) {
    let mut input_path: Option<String> = None;
    let mut advanced: bool = false;

    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--advanced" | "-a" => advanced = true,
            _ => {
                if input_path.is_some() {
                    panic!("Unexpected argument: {arg}")
                }
                input_path = Some(arg)
            }
        }
    }

    (input_path.unwrap_or("input.txt".to_string()), advanced)
}

fn solve() -> io::Result<()> {
    let (input_path, advanced) = parse_arguments();
    println!("input={input_path} advanced={advanced}");

    let raw_input = fs::read_to_string(input_path)?;
    let queries = raw_input.trim().split("\n");
    let mut total_length = 0;
    let mut impossible_input: Vec<usize> = Vec::new();

    for (ln_idx, q_str) in queries.enumerate() {
        print!("q={}", q_str);

        let query: Vec<char> = q_str.to_string().trim().chars().collect();
        let candidate_permutator = Permutator::new(query.len(), vec!['r', 'o', 'y', 'g', 'b', 'v']);

        let mut solution: Option<String> = None;

        for x in candidate_permutator {
            if validate_completion(&x.chars().collect(), &query) {
                solution = Some(x);
                break;
            }
        }

        match solution {
            Some(x) => {
                println!(" sol={} len={}", x, x.len());
                total_length += x.len();
            }
            None => {
                println!(" sol=<na>");
                impossible_input.push(ln_idx);
            }
        }
    }

    println!("total={}", total_length);

    if impossible_input.len() > 0 {
        print!("warning: no solution at indexes ");
        for i in impossible_input {
            print!("{} ", i)
        }
        print!("\n");
    }

    Ok(())
}

fn main() {
    match solve() {
        Ok(_) => {}
        Err(e) => {
            println!("{e}")
        }
    }
}
