use regex::Regex;
use std::collections::{HashMap, VecDeque, HashSet};
use std::ops::{Add, Mul};

#[derive(Debug)]
struct Graph {
    nodes: Vec<i32>,
    state_to_node: HashMap<i32, usize>,
    adj: Vec<Vec<(usize, fn(i32, String) -> String, String)>>,
}

impl Graph {
    fn new() -> Self {
        Self {
            nodes: Vec::new(),
            state_to_node: HashMap::new(),
            adj: Vec::new(),
        }
    }

    fn get_or_add_node(&mut self, state: i32) -> usize {
        if let Some(&idx) = self.state_to_node.get(&state) {
            return idx;
        }
        let index = self.nodes.len();
        self.nodes.push(state);
        self.adj.push(Vec::new());
        self.state_to_node.insert(state, index);
        index
    }

    fn try_add_transition(
        &mut self,
        u: usize,
        func: fn(i32, String) -> String,
        instruction: String,
    ) -> Option<usize> {
        let current_state = self.nodes[u];

        let raw_output = func(current_state, instruction.clone());
        let next_state: i32 = raw_output.parse().unwrap_or(0);

        if next_state.to_string().len() >=4 {
            return None;
        }

        let v = self.get_or_add_node(next_state);

        let already_exists = self.adj[u]
            .iter()
            .any(|(dest, _, instr)| *dest == v && instr == &instruction);

        if !already_exists {
            self.adj[u].push((v, func, instruction));
        }

        Some(v)
    }

    fn try_add_transition_pt2(
        &mut self,
        u: usize,
        func: fn(i32, String) -> String,
        instruction: String,
        states: &mut HashSet<i32>
    ) -> Option<usize> {
        let current_state = self.nodes[u];

        let raw_output = func(current_state, instruction.clone());
        let next_state: i32 = raw_output.parse().unwrap_or(0);

        if next_state == current_state {
            return None;
        }

        if !states.insert(next_state){
            return None;
        }

        if next_state.to_string().len() > 4 {
            return None;
        }

        let v = self.get_or_add_node(next_state);

        let already_exists = self.adj[u]
            .iter()
            .any(|(dest, _, instr)| *dest == v && instr == &instruction);

        if !already_exists {
            self.adj[u].push((v, func, instruction));
        }

        Some(v)
    }

    fn propagate_and_print(&self, root: usize, states: &mut HashSet<i32>) {
        let initial_state = self.nodes[root];
        println!("==========================================");
        println!("[Nodo {}] Stato iniziale: {}", root, initial_state);

        let mut path = vec![false; self.nodes.len()];
        path[root] = true;

        let edges = &self.adj[root];
        for (i, (v, func, instruction)) in edges.iter().enumerate() {
            let is_last = i == edges.len() - 1;
            self.propagate_recursive(
                *v,
                *func,
                instruction,
                initial_state,
                "",
                is_last,
                &mut path,
                states
            );
        }
        println!("==========================================\n");
    }

    fn propagate_recursive(
        &self,
        u: usize,
        func: fn(i32, String) -> String,
        instruction: &str,
        current_state: i32,
        prefix: &str,
        is_last: bool,
        path: &mut Vec<bool>,
        states: &mut HashSet<i32>
    ) {
        //let connector = if is_last { "└──" } else { "├──" };

        let raw_output = func(current_state, instruction.to_string());
        let next_state: i32 = raw_output.parse().unwrap_or(0);

        if path[u] {
            // println!(
            //     "{}{} [{}] (stato: {} -> {}) ──▶ [Nodo {} | stato: {}] [CICLO RILEVATO]",
            //     prefix, connector, instruction, current_state, next_state, u, self.nodes[u]
            // );
            states.insert(self.nodes[u]);
            return;
        }

        // println!(
        //     "{}{} [{}] (stato: {} -> {}) ──▶ [Nodo {} | stato: {}]",
        //     prefix, connector, instruction, current_state, next_state, u, self.nodes[u]
        // );
        states.insert(self.nodes[u]);
        path[u] = true;

        let child_prefix = format!("{}{}", prefix, if is_last { "    " } else { "│   " });

        let edges = &self.adj[u];
        for (i, (v, next_func, next_instruction)) in edges.iter().enumerate() {
            let child_is_last = i == edges.len() - 1;
            self.propagate_recursive(
                *v,
                *next_func,
                next_instruction,
                next_state,
                &child_prefix,
                child_is_last,
                path,
                states
            );
        }

        path[u] = false;
    }
}

fn push(n: i32, a: String) -> String {
    if n == 0 {
        a.replace("[", "")
            .replace("]", "")
            .parse::<i32>()
            .unwrap()
            .to_string()
    } else {
        n.to_string().add(
            a.replace("[", "")
                .replace("]", "")
                .parse::<i32>()
                .unwrap()
                .to_string()
                .as_str(),
        )
    }
}

fn mult(n: i32, a: String) -> String {
    (n.mul(a.replace("[*", "").replace("]", "").parse::<i32>().unwrap())).to_string()
}

fn div(n: i32, a: String) -> String {
    (n.strict_div(a.replace("[/", "").replace("]", "").parse::<i32>().unwrap())).to_string()
}

fn repl(n: i32, a: String) -> String {
    n.to_string().replace(
        a.chars().nth(1).unwrap(),
        a.chars().nth(4).expect("0").to_string().as_str(),
    )
}

fn oct(n: i32) -> String {
    format!("{n:o}")
}

fn bksp(n: i32) -> String {
    let mut n_str = n.to_string();
    n_str.pop();
    n_str
}

fn apply_function(n: i32, instruction: String) -> String {
    let push_re: Regex = Regex::new(r"\[\d+\]").unwrap();
    let mult_re: Regex = Regex::new(r"\[\*\d+\]").unwrap();
    let div_re: Regex = Regex::new(r"\[\/\d+\]").unwrap();
    let repl_re: Regex = Regex::new(r"\[\d+\->\d+\]").unwrap();
    let oct_re: Regex = Regex::new(r"\[oct\]").unwrap();
    let bksp_re: Regex = Regex::new(r"\[bksp\]").unwrap();

    if push_re.find(&instruction).is_some() {
        push(n, instruction)
    } else if mult_re.find(&instruction).is_some() {
        mult(n, instruction)
    } else if div_re.find(&instruction).is_some() {
        div(n, instruction)
    } else if repl_re.find(&instruction).is_some() {
        repl(n, instruction)
    } else if oct_re.find(&instruction).is_some() {
        oct(n)
    } else if bksp_re.find(&instruction).is_some() {
        bksp(n)
    } else {
        "panic".to_string()
    }
}

fn part1(input: String){
    let instructions: Vec<&str> = input.split_whitespace().collect();
    let mut graph = Graph::new();
    let states: &mut HashSet<i32> = &mut HashSet::new();


    let root = graph.get_or_add_node(0);
    let max_depth = 3;
    let mut queue = VecDeque::new();
    queue.push_back((root, 0));

    while let Some((current_node, depth)) = queue.pop_front() {
        if depth >= max_depth {
            continue;
        }

        for &instruction in &instructions {
            if let Some(next_node) =
                graph.try_add_transition(current_node, apply_function, instruction.to_string())
            {
                queue.push_back((next_node, depth + 1));
            }
        }
    }

    graph.propagate_and_print(root, states);

    let mut sum = 0;

    for i in states.iter(){
        sum+=i
    }

    println!("{:#?}", sum);
}

fn part2(input: String) {
    let instructions: Vec<&str> = input.split_whitespace().collect();
    let mut graph = Graph::new();
    let states: &mut HashSet<i32> = &mut HashSet::new();
    let states_already_seen:&mut HashSet<i32> = &mut HashSet::new();


    let root = graph.get_or_add_node(0);
    let max_depth = 20;
    let mut queue: VecDeque<(usize, i32)> = VecDeque::new();
    queue.push_back((root, 0));

    while let Some((current_node, depth)) = queue.pop_front() {
        if depth >= max_depth {
            continue;
        }

        for &instruction in &instructions {
            if let Some(next_node) =
                graph.try_add_transition_pt2(current_node, apply_function, instruction.to_string(), states_already_seen)
            {
                queue.push_back((next_node, depth + 1));
            }
        }
    }

    graph.propagate_and_print(root, states);

    let mut sum: i32 = 0;
    
    for i in states.iter(){
        sum+=i
    }

    println!("{:#?}", sum);
}

fn main() {
    let input = std::fs::read_to_string("input/day05.txt").unwrap();

    part1(input.clone());
    part2(input.clone());
}