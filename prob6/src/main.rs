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

fn dijkstra(src: i32, graph : &HashMap<i32, HashSet<i32>>) -> HashMap<i32, i32> {
    let mut dist = HashMap::new();
    let mut dq = VecDeque::new();
    dq.push_back((src, 0));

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
    return dist;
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

    let d1 = dijkstra(1, &graph);
    let d2 = dijkstra(2, &graph);
    let d3 = dijkstra(3, &graph);

    // 31 16 35

    let x = 29;
    let y = 59;

    fn ok(v: i32, x: i32, y: i32, d1: &HashMap<i32,i32>, d2: &HashMap<i32,i32>, d3: &HashMap<i32,i32>) -> bool {
        ((x-47).abs() + (y-30).abs() == d1[&v]) &&
        ((x-29).abs() + (y-59).abs() == d2[&v]) &&
        ((x-56).abs() + (y-35).abs() == d3[&v])
    }

    // let x = 11;
    // let y = 20;

    // fn ok(x: i32, y: i32) -> bool {
    //     (x-11).abs() + (y-20).abs() == 3 &&
    //     (x-10).abs() + (y-22).abs() == 2 &&
    //     (x-12).abs() + (y-20).abs() == 2
    // }

    // let radius = 16;
    // for i in -radius..=radius {
    //     let nx: i32 = x + i;
    //     let ny1: i32 = radius - (x-nx).abs() + y;
    //     let ny2: i32 = (x-nx).abs() - radius + y;
    //     assert!((nx-x).abs() + (ny1-y).abs() == radius);
    //     assert!((nx-x).abs() + (ny2-y).abs() == radius);
    //     // println!("{} {} {}", nx, ny1, ny2);

    //     if ok(nx, ny1) {
    //         println!("ans {} {}", nx, ny1);
    //     } else if ok(nx, ny2) {
    //         println!("ans {} {}", nx, ny2);
    //     }
    // }

    // for i in graph.keys() {
    //     println!("{} | {} {} {}", *i, d1[i], d2[i], d3[i]);
    // }

    println!("{:?}", graph[&1]);
    let a = vec![438, 850, 1608, 604];
    for i in a {
        println!("{} {} {}", d1[&i], d2[&i], d3[&i]);
    }

    let mut dq = VecDeque::new();
    let mut coords = HashMap::new();
    dq.push_back((1,47,30));
    dq.push_back((2,29,59));
    dq.push_back((3,56,35));
    while let Some((u,x,y)) = dq.pop_back() {
        if coords.contains_key(&u) {
            continue;
        }
        coords.insert(u, (x,y));
        let dx = vec![0,0,1,-1];
        let dy = vec![1,-1,0,0];
        for &v in graph[&u].iter() {
            for i in 0..4 {
                let nx = x + dx[i];
                let ny = y + dy[i];
                if ok(v, nx, ny, &d1, &d2, &d3) {
                    dq.push_back((v, nx, ny));   
                }
            }
        }
    }

    assert!(coords.len() == 1681);
    println!("{:?}", coords[&2026]);
    
}