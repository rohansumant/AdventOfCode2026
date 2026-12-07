// Input : [0->3] [/2] [9] [bksp] [oct] [*5] [1->9] [4] [*7]

// struct Display {
//     n: i32,
// }

/*
This^ is a by-product of a mental laziness. These operations shouldn't be modeled as stateful behavior.
Instead, it's better to model these as immutable operations that return a value that can then be consumed
by a dfs algorithm
 */

// impl Display {
//     fn new() -> Self {
//         return Self {
//             n: 0,
//         }
//     }

//     fn replace(&mut self, x: i32, y: i32) {
//         if self.n == 0 {
//             return;
//         }
//         let mut n = self.n;
//         let mut a = vec![];
//         while n > 0 {
//             a.push(n % 10);
//             n /= 10;
//         }
//         a.reverse();
//         for i in a.iter_mut() {
//             if *i == x {
//                 *i = y;
//             }
//         }
//         self.n = a.iter().fold(0, |acc, &x| acc * 10 + x);
//     }

//     fn div(&mut self, x: i32) {
//         if self.n == 0 {
//             return;
//         }
//         self.n /= x;
//     }

//     fn mul(&mut self, x: i32) {
//         if self.n == 0 {
//             return;
//         }
//         self.n *= x;
//     }

//     fn bksp(&mut self, x: i32) {
//         if self.n == 0 {
//             return;
//         }
//         self.n /= 10;
//     }

//     fn append(&mut self, x: i32) {
//         self.n = self.n * 10 + x;
//     }

//     fn octal(&mut self, x: i32) {
//         if self.n == 0 {
//             return;
//         }
//         let mut a = vec![];
//         let mut n = self.n;
//         while n > 0 {
//             a.push(n % 8);
//             n /= 8;
//         }
//         a.reverse();
//         self.n = a.iter().fold(0, |acc, &x| acc * 10 + x);
//     }
// }

use std::collections::HashMap;

fn replace(n: i32, x: i32, y: i32) -> i32 {
    if n == 0 {
        return if x == 0 {y} else {0};
    }
    let mut n = n;
    let mut a = vec![];
    while n > 0 {
        a.push(n % 10);
        n /= 10;
    }
    a.reverse();
    assert!(a[0] > 0);
    // if a.len() == 0 {
    //     a.push(0);
    // }
    for i in a.iter_mut() {
        if *i == x {
            *i = y;
        }
    }
    a.iter().fold(0, |acc, &x| acc * 10 + x)
}

fn div(n: i32, x: i32) -> i32 {
    n / x
}

fn mul(n: i32, x: i32) -> i32 {
    n * x
}

fn bksp(n: i32) -> i32 {
    n / 10
}

fn append(n: i32, x: i32) -> i32 {
    n * 10 + x
}

fn octal(n: i32) -> i32 {
    if n == 0 {
        return 0;
    }
    let mut a = vec![];
    let mut n = n;
    while n > 0 {
        a.push(n % 8);
        n /= 8;
    }
    a.reverse();
    a.iter().fold(0, |acc, &x| acc * 10 + x)
}

// This is a sub-optimal search strategy; BFS would improve performance as
// each visit to `n` is guaranteed to be optimal.
fn part1(n: i32, it: i32, mp: &mut HashMap<i32, i32>) {
    if it == 4 || mp.contains_key(&n) && mp[&n] <= it {
        return;
    }
    mp.insert(n, it);

    // [0->3] [/2] [9] [bksp] [oct] [*5] [1->9] [4] [*7]
    part1(replace(n, 0, 3), it + 1, mp);
    part1(div(n, 2), it + 1, mp);
    part1(append(n, 9), it + 1, mp);
    part1(bksp(n), it + 1, mp);
    part1(octal(n), it + 1, mp);
    part1(mul(n, 5), it + 1, mp);
    part1(replace(n, 1, 9), it + 1, mp);
    part1(append(n, 4), it + 1, mp);
    part1(mul(n, 7), it + 1, mp);
}

fn part2(n: i32, it: i32, mp: &mut HashMap<i32, i32>) {
    if n > 9999 || (mp.contains_key(&n) && mp[&n] <= it) {
        return;
    }
    mp.insert(n, it);

    // [0->3] [/2] [9] [bksp] [oct] [*5] [1->9] [4] [*7]
    part2(replace(n, 0, 3), it + 1, mp);
    part2(div(n, 2), it + 1, mp);
    part2(append(n, 9), it + 1, mp);
    part2(bksp(n), it + 1, mp);
    part2(octal(n), it + 1, mp);
    part2(mul(n, 5), it + 1, mp);
    part2(replace(n, 1, 9), it + 1, mp);
    part2(append(n, 4), it + 1, mp);
    part2(mul(n, 7), it + 1, mp);

    // part2(append(n, 9), it + 1, mp);
    // part2(mul(n, 9), it + 1, mp);
    // part2(div(n, 2), it + 1, mp);
    // part2(replace(n, 1, 9), it + 1, mp);
    // part2(octal(n), it + 1, mp);
    // part2(bksp(n), it + 1, mp);

}

fn main() {
    

    // assert!(octal(octal(123)) == 255);
    assert!(octal(135) == 207);
    assert!(replace(123, 1, 9) == 923);
    assert!(replace(121, 1, 9) == 929);
    assert!(replace(112, 1, 9) == 992);
    assert!(replace(101, 1, 8) == 808);
    assert!(replace(0, 0, 3) == 3);
    assert!(replace(10, 0, 3) == 13);
    assert!(append(0, 3) == 3);
    assert!(div(118, 7) == 16);

    // part1(0, 0, &mut mp);

    // assert!(mp.contains_key(&99));

    // Part 1
    // let mut mp = HashMap::new();
    // println!("{:?}", mp);
    // println!("{}", mp.keys().fold(0, |accum, &x| { accum + x}));

    // Part 2
    let mut mp = HashMap::new();
    part2(0,0, &mut mp);
    println!("{}", mp.keys().fold(0i64, |accum, &x| { accum + (x as i64)}));

    // Tries:
    // 35332647


}
