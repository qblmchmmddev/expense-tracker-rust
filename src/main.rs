use std::{fs::File, io::Write};

use chrono::{DateTime, Datelike, Utc};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Add {
        #[arg(long)]
        description: String,

        #[arg(long)]
        amount: u64,
    },
    List,
    Summary {
        #[arg(long)]
        month: Option<u32>,
    },
    Delete {
        #[arg(long)]
        id: u64,
    },
}

#[derive(Serialize, Deserialize, Default)]
struct ExpenseData {
    expenses: Vec<Expense>,
    id_counter: u64,
}

#[derive(Serialize, Deserialize)]
struct Expense {
    id: u64,
    date: DateTime<Utc>,
    description: String,
    amount: u64,
}

fn save_data(data: &ExpenseData) {
    let data_json = serde_json::to_string_pretty(data).expect("Serialize to json");
    let mut file = File::create("expenses.json").expect("Expenses json file");
    file.write_all(data_json.as_bytes())
        .expect("Save tasks json");
}

fn get_data() -> ExpenseData {
    let json_file = File::open("expenses.json");
    if let Ok(json_file) = json_file {
        let expense_data = serde_json::from_reader::<_, ExpenseData>(json_file);
        expense_data.unwrap_or_default()
    } else {
        ExpenseData::default()
    }
}

fn add(description: String, amount: u64) {
    let mut data = get_data();
    let id = data.id_counter;
    let now = Utc::now();
    let new_expense = Expense {
        id,
        date: now,
        description,
        amount,
    };
    data.expenses.push(new_expense);
    data.id_counter += 1;
    save_data(&data);
    println!("Expense added successfully (ID: {})", id);
}

fn list() {
    let data = get_data();
    println!("ID\tDate\t\tDescription\tAmount");
    data.expenses.iter().for_each(|e| {
        println!(
            "{}\t{}\t{}\t\t${}",
            e.id,
            e.date.format("%Y-%m-%d"),
            e.description,
            e.amount
        )
    });
}

fn summary(month: Option<u32>) {
    let data = get_data();
    let total_expense = if let Some(month) = month {
        data.expenses
            .iter()
            .filter(|e| e.date.month() == month)
            .fold(0, |a, b| a + b.amount)
    } else {
        data.expenses.iter().fold(0, |a, b| a + b.amount)
    };
    println!("Total expenses: ${}", total_expense);
}

fn delete(id: u64) {
    let mut data = get_data();
    let item_to_delete_index = data.expenses.iter().position(|e| e.id == id);
    if let Some(item_to_delete_index) = item_to_delete_index {
        data.expenses.remove(item_to_delete_index);
        save_data(&data);
        println!("Expense deleted successfully (ID: {})", id);
    } else {
        println!("No expense with id {}", id);
    }
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Add {
            description,
            amount,
        } => add(description, amount),
        Commands::List => list(),
        Commands::Summary { month } => summary(month),
        Commands::Delete { id } => delete(id),
    }
}
