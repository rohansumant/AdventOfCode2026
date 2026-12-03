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

fn main() {
    let mut scan = Scan::new();
    scan.read();

    let mut hash_map: HashMap<i32, i32> = HashMap::new();
    while let Some(token) = scan.next() {
        let a : i32 = token.parse().unwrap();
        *hash_map.entry(a).or_insert(0) += 1;
    }

    let mut ls = vec![];
    for (k, v) in hash_map.iter() {
        ls.push((k,v));
    }
    let n = ls.len();
    ls.sort_by(|a, b| {b.1.cmp(a.1)});
    // println!("{:?}", ls);

    let mut ans1 = 1i64;
    let mut ans2: i64 = 1i64;
    for i in 0..3 {
        ans1 *= *ls[i].0 as i64;
    }

    for i in (n-3)..n {
        ans2 *= *ls[i].0 as i64;
    }

    println!("{} {}", ans1, ans2);
}

