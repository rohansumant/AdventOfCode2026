use std::collections::HashMap;
use std::collections::{HashSet, VecDeque};
use std::{io, io::Read};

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
        let parts: Vec<&str> = line.split('-').collect();
        let u: i32 = parts[0].parse().unwrap();
        for i in parts[1].split(',') {
            let v: i32 = i.parse().unwrap();
            graph.entry(u).or_insert(HashSet::new()).insert(v);
            graph.entry(v).or_insert(HashSet::new()).insert(u);
        }
    }
    //print!("{:?}", graph);

    // Part 1
    // let mut ls : Vec<i32> = graph.keys().copied().collect();
    // while ls.len() > 1 {
    //     ls.sort_by(|a, b| {graph[b].len().cmp(&(graph[a].len()))});
    //     let mn = graph[ls.last().unwrap()].len();
    //     let mut cls = vec![];
    //     while graph[ls.last().unwrap()].len() == mn {
    //         let u = ls.pop().unwrap();
    //         cls.push(u);
    //     }
    //     for u in cls {
    //         graph.remove(&u);
    //         for hs in graph.values_mut() {
    //             hs.remove(&u);
    //         }
    //     }
    // }
    // println!("{}",ls[0]);

    // Part 2
    // println!("{:?}", graph.len());
    // for i in graph.keys() {
    //     println!("{} -> {}", i, graph[i].len());
    // }

    let mut dist = HashMap::new();
    let mut dq = VecDeque::new();
    dq.push_back((2026, 0));

    while let Some((u, d)) = dq.pop_front() {
        if dist.contains_key(&u) {
            continue;
        }
        dist.insert(u, d);
        // println!("processed {}", u);
        for &v in graph[&u].iter() {
            dq.push_back((v, d + 1));
        }
    }

    println!("{} {} {}", dist[&1], dist[&2], dist[&3]);
    // 31 16 35

    let x = 29;
    let y = 59;

    fn ok(x: i32, y: i32) -> bool {
        ((x-47).abs() + (y-30).abs() == 31) &&
        ((x-29).abs() + (y-59).abs() == 16) &&
        ((x-56).abs() + (y-35).abs() == 35)
    }

    // let x = 11;
    // let y = 20;

    // fn ok(x: i32, y: i32) -> bool {
    //     (x-11).abs() + (y-20).abs() == 3 &&
    //     (x-10).abs() + (y-22).abs() == 2 &&
    //     (x-12).abs() + (y-20).abs() == 2
    // }

    let radius = 16;
    for i in -radius..=radius {
        let nx: i32 = x + i;
        let ny1: i32 = radius - (x-nx).abs() + y;
        let ny2: i32 = (x-nx).abs() - radius + y;
        assert!((nx-x).abs() + (ny1-y).abs() == radius);
        assert!((nx-x).abs() + (ny2-y).abs() == radius);
        // println!("{} {} {}", nx, ny1, ny2);

        if ok(nx, ny1) {
            println!("ans {} {}", nx, ny1);
        } else if ok(nx, ny2) {
            println!("ans {} {}", nx, ny2);
        }
    }


}

// ans 29 43 (X)
// ans 30 44 (X)
// ans 31 45 (X)
// ans 32 46 (X)
// ans 33 47 (X)
// ans 34 48
// ans 35 49
// ans 36 50
// ans 37 51
// ans 38 52
// ans 39 53
// ans 40 54
// ans 41 55
// ans 42 56
// ans 43 57
// ans 44 58
// ans 45 59 (X)