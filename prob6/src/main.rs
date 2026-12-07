use std::collections::HashSet;
use std::{io::self, io::Read};
use std::{collections::HashMap};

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
    let mut graph = HashMap::new();
    while let Some(line) = scan.next() {
        let parts : Vec<&str> = line.split('-').collect();
        let u: i32 = parts[0].parse().unwrap();
        for i in parts[1].split(',') {
            let v : i32 = i.parse().unwrap();
            graph.entry(u).or_insert(HashSet::new()).insert(v);
            graph.entry(v).or_insert(HashSet::new()).insert(u);
        }
    }
    print!("{:?}", graph);

    let mut ls : Vec<i32> = graph.keys().copied().collect();
    while ls.len() > 1 {
        ls.sort_by(|a, b| {graph[b].len().cmp(&(graph[a].len()))});
        let mn = graph[ls.last().unwrap()].len();
        let mut cls = vec![];
        while graph[ls.last().unwrap()].len() == mn {
            let u = ls.pop().unwrap();
            cls.push(u);
            
        }
        for u in cls {
            graph.remove(&u);
            for hs in graph.values_mut() {
                hs.remove(&u);
            }
        }
    }

    println!("{}",ls[0]);
    
}
