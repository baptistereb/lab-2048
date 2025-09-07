use rand::Rng; // import trait to make the `random_range` method available (Rng = Random number generator)
use std::collections::HashMap; // import hashmap
use crate::board::*;

pub fn select_action(board: PlayableBoard) -> Option<Action> {
    select_action_expectimax(board, 4)
}

pub fn select_action_randomly(board: PlayableBoard) -> Option<Action> {
    // iterate through all actions and keep the applicable ones
    let mut applicable_actions: Vec<Action> = Vec::new();
    for action in ALL_ACTIONS {
        if let Some(_succ) = board.apply(action) {
            // action is applicable
            applicable_actions.push(action);
        } else {
            // action is not aplicable, ignore
        }
    }

    // if there is no available actions, return `None` immediately
    let num_actions = applicable_actions.len();
    if num_actions == 0 {
        // no available action
        return None;
    }

    // otherwise, randomly pick an action among the applicable ones
    let randomly_selected_action_index = rand::rng().random_range(0..num_actions);
    let randomly_selected_action = applicable_actions[randomly_selected_action_index];
    Some(randomly_selected_action)
}

pub fn select_action_greedily(board: PlayableBoard) -> Option<Action> {
    // iterate through all actions and keep the applicable ones
    let mut applicable_actions: Vec<(Action, f32)> = Vec::new();
    for action in ALL_ACTIONS {
        if let Some(_succ) = board.apply(action) {
            // action is applicable + his score
            let score = _succ.evaluate();
            applicable_actions.push((action, score));
        } // else ignore
    }

    if let Some((best_action, _)) = applicable_actions.iter().max_by(|a, b| a.1.partial_cmp(&b.1).unwrap()) {
        Some(*best_action)
    } else {
        None
    }
}
pub fn select_action_expectimax(board: PlayableBoard, max_depth: usize) -> Option<Action> {
    //let mut stats = Stats::default();
    let mut randables_evaluations: HashMap<RandableBoard, f32> = HashMap::new();

    let mut applicable_actions: Vec<(Action, f32)> = Vec::new();
    for action in ALL_ACTIONS {
        if let Some(_succ) = board.apply(action) {
            applicable_actions.push((action, evaluate_randable(_succ, max_depth-1, /*&mut stats,*/ &mut randables_evaluations)));
        } // else ignore
    }

    if let Some((best_action, _)) = applicable_actions.iter().max_by(|a, b| a.1.partial_cmp(&b.1).unwrap()) {
        Some(*best_action)
    } else {
        None
    }
}


fn evaluate_randable(board: RandableBoard, remaining_actions: usize, /*stats: &mut Stats,*/ randables_evaluations: &mut HashMap<RandableBoard, f32>) -> f32 {
    if randables_evaluations.contains_key(&board) {
        return *randables_evaluations.get(&board).unwrap();
    } else {
        if remaining_actions == 0 {
            board.evaluate()
        } else {
            let mut sum: f32 = 0.0;

            for (proba, succ) in board.successors() {
                sum += proba * evaluate_playable(succ, remaining_actions, /*stats,*/ randables_evaluations);
            }

            randables_evaluations.insert(board.clone(), sum); // Utiliser clone pour insérer la structure
            sum
        }
    }
}

fn evaluate_playable(board: PlayableBoard, remaining_actions: usize, /*stats: &mut Stats,*/ randables_evaluations: &mut HashMap<RandableBoard, f32>) -> f32 {
    let mut applicable_actions: Vec<(Action, f32)> = Vec::new();
    for action in ALL_ACTIONS {
        if let Some(_succ) = board.apply(action) {
            applicable_actions.push((action, evaluate_randable(_succ, remaining_actions-1, /*stats,*/ randables_evaluations)));
        } // else ignore
    }

    if let Some((_, eval)) = applicable_actions.iter().max_by(|a, b| a.1.partial_cmp(&b.1).unwrap()) { *eval } else { -1.0 }
}

/// A small structure to accumulated statistics accros deeply nested calls
#[derive(Default)]
struct Stats {
    /// number of time the evaluation method is called on
    pub num_evals: usize,
}

impl std::fmt::Display for Stats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Num evals: {}", self.num_evals)?;
        Ok(())
    }
}
