use std::io::{self, Read};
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

fn part1(arr: &Vec<Vec<char>>) -> i32 {
    let n = arr.len();
    let m = arr[0].len();
    // println!("{} {}", n, m);

    let mut ans = 0;
    for len in 2..(n + 1) {
        for i in (len - 1)..n {
            for j in (len - 1)..m {
                let points = vec![
                    arr[i + 1 - len][j + 1 - len],
                    arr[i + 1 - len][j],
                    arr[i][j + 1 - len],
                    arr[i][j],
                ];
                if points.iter().all(|x| *x == '#') {
                    ans += 1;
                }
            }
        }
    }
    return ans;
}

fn valid(arr: &Vec<Vec<char>>, x: usize, y: usize, next: &Vec<(i32, i32)>) -> bool {
    let mut x = x as i32;
    let mut y = y as i32;
    let n = arr.len() as i32;
    for i in 0..4 {
        let nx = x + next[i].0;
        let ny = y + next[i].1;
        if nx.min(ny) < 0 || nx.max(ny) >= n {
            return false;
        }
        if arr[nx as usize][ny as usize] != '#' {
            return false;
        }
        x = nx;
        y = ny;
    }
    true
}

fn part2(arr: &Vec<Vec<char>>) -> i32 {
    let n = arr.len();
    let m = arr[0].len();
    assert!(n == m);

    let mut ans = 0;
    for i in 0..n {
        for j in 0..m {
            for k in (i+1)..n {
                for l in j..m {
                    if arr[i][j] == '#' && arr[k][l] == '#' {
                        let dx = (k as i32) - (i as i32);
                        let dy = (l as i32) - (j as i32);
                        let next1 = vec![(dx, dy), (dy, -dx), (-dx, -dy), (-dy, dx)];
                        // Don't need next2; symmetry covers it already
                        // let next2 = vec![(dx, dy), (-dy, dx), (-dx, -dy), (dy, -dx)];
                        if valid(arr, i, j, &next1) {
                            ans += 1;
                        }
                        // if valid(arr, i, j, &next2) {
                        //     ans += 1;
                        // }
                    }
                }
            }
        }
    }
    return ans;
}

fn main() {
    let mut scan = Scan::new();
    scan.read();
    let mut arr = Vec::new();
    while let Some(token) = scan.next() {
        let a: Vec<char> = token.chars().collect();
        arr.push(a);
    }
    // println!("{} {}", n, m);

    // let ans = part1(&arr);

    let ans = part2(&arr);

    println!("{}", ans);
}

/*
2,0 0,4 4,6 6,2
-2,4 -4,2 2,-4, -4,-2

x,y y,-x x,-y, -x,-y
x,y -y,x -x,-y x,-y


 */
