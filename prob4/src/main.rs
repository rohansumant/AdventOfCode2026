use std::{
    collections::{HashMap}, io::{self, Read},
};

struct Scan {
    tokens: Vec<String>,
}

impl Scan {
    fn new() -> Scan {
        return Self { tokens: vec![] };
    }

    fn read(&mut self) {
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer).unwrap();
        for token in buffer.split_whitespace() {
            self.tokens.push(token.to_string());
        }
        self.tokens.reverse();
    }

    fn next(&mut self) -> Option<String> {
        return self.tokens.pop();
    }
}

fn solve(inp: Vec<char>) -> i32 {
    let n = inp.len();
    for ans in 1..n {
        let mut mp = HashMap::new();
        for i in 0..ans {
            mp.insert(i, inp[i]);
        }
        let mut ok = true;
        for i in (ans..n).step_by(ans) {
            for j in 0..ans {
                let ix = i+j;
                if ix >= n {
                    break;
                }
                if mp[&j] != inp[ix] {
                    if mp[&j] == '?' {
                        mp.insert(j, inp[ix]);
                    } else if inp[ix] == '?' {
                        // OK
                    } else {
                        // conflict!
                        ok = false;
                        break;
                    }
                }
            }
            if !ok {
                break;
            }
        }
        if ok {
            return ans as i32;
        }
    }
    return n as i32;
}

fn part1(inp: &Vec<String>) -> i32 {
    let mut ans = 0;
    for i in inp.iter() {
        ans += solve(i.chars().collect());
    }
    return ans;
}

fn main() {
    let mut scan = Scan::new();
    scan.read();

    let mut inp = Vec::new();
    while let Some(token) = scan.next() {
        inp.push(token);
    }

    let ans = part1(&inp);
    print!("{}", ans);

}

