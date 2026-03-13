use std::io::{self, Write};

// class/grade pairing
#[derive(Debug)]
struct ClassRecord {
    class_name: String,
    grade: f32,
}

// A student has a name and a list of grades.
#[derive(Debug)]
struct Student {
    name: String,
    records: Vec<ClassRecord>,
}

// functions

// Takes ownership of `name`, `class` and `grade`,
// builds a new student and returns it.

fn create_student(name: String, class: String, grade: f32) -> Student {
    let mut student = Student { name, records: Vec::new() };
    student.records.push(ClassRecord { class_name: class, grade });
    student
}

// Borrows a mutable reference to `student` and adds another record.
fn add_grade(student: &mut Student, class: String, grade: f32) {
    student.records.push(ClassRecord { class_name: class, grade });
}

fn main() {
    // Mutable vector that will grow as we add students
    let mut students = Vec::<Student>::new();
    // immutable variable so we can say we have one, limits how many students we can have
    let max_students = 10;

    loop {
        println!("\n=== Grade Tracking System ===");
        println!("1. Add new student with first grade");
        println!("2. Add grade to existing student");
        println!("3. Show all grades");
        println!("4. Exit (max students: {})", max_students);

        print!("Enter your choice: ");
        io::stdout().flush().unwrap();          // this line makes sure the prompt shows by pushing out the whole buffer

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        let input = input.trim();

        match input { // this is like a switch, pick a menu option
            "1" => add_new_student_interactive(&mut students),
            "2" => add_grade_to_existing(&mut students),
            "3" => show_all_students(&students),
            "4" => {
                println!("Exiting. Goodbye!");
                break;
            }
            _ => println!("Invalid choice, try again."),
        }

        // stop if we hit the maximum (just for demo purposes)
        if students.len() >= max_students as usize {
            println!("\nReached the maximum number of students ({})!", max_students);
            break;
        }
    }
}


// Prompt the user for name, class and grade, then add a new student
fn add_new_student_interactive(students: &mut Vec<Student>) {
    // read name
    print!("Enter student's name: ");
    io::stdout().flush().unwrap();
    let mut name = String::new();
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");
    let name = name.trim().to_string(); // immutable local variable

    // read class
    print!("Enter class name: ");
    io::stdout().flush().unwrap();
    let mut class = String::new();
    io::stdin()
        .read_line(&mut class)
        .expect("Failed to read line");
    let class = class.trim().to_string();

    // read grade
    print!("Enter grade (0.0 – 100.0): ");
    io::stdout().flush().unwrap();
    let mut grade_str = String::new();
    io::stdin()
        .read_line(&mut grade_str)
        .expect("Failed to read line");
    let grade: f32 = match grade_str.trim().parse() {
        Ok(g) => g,
        Err(_) => {
            println!("Invalid grade input. Aborting.");
            return;
        }
    };

    // Use the ownership‑transferring function
    let new_student = create_student(name, class, grade);
    students.push(new_student);

    println!("Student added successfully!");
}

// Add a grade to an existing student for borrowing
fn add_grade_to_existing(students: &mut Vec<Student>) {
    if students.is_empty() {
        println!("No students in the system yet.");
        return;
    }

    // List current students with numbers.
    for (i, s) in students.iter().enumerate() {
        println!("{}: {}", i + 1, s.name);
    }

    print!("Select student number to add grade: ");
    io::stdout().flush().unwrap();
    let mut idx_str = String::new();
    io::stdin()
        .read_line(&mut idx_str)
        .expect("Failed to read line");

   
    let idx = match idx_str.trim().parse::<usize>() {
        Ok(n) if n > 0 && n < students.len() => n - 1,   // if input is in the range of students
        _ => {
            println!("Invalid student number."); // else say it's invalid and give up
            return;
        }
    };

    let student_ref = &mut students[idx];
    println!("Adding grade to {}.", student_ref.name);

    print!("Enter class name: ");
    io::stdout().flush().unwrap();
    let mut class = String::new();
    io::stdin()
        .read_line(&mut class)
        .expect("Failed to read line");
    let class = class.trim().to_string();

    print!("Enter grade (0.0 – 100.0): ");
    io::stdout().flush().unwrap();
    let mut grade_str = String::new();
    io::stdin()
        .read_line(&mut grade_str)
        .expect("Failed to read line");
    let grade: f32 = match grade_str.trim().parse() {
        Ok(g) => g,
        Err(_) => {
            println!("Invalid grade input. Aborting.");
            return;
        }
    };

    // Borrow the student mutably and add a record
    add_grade(student_ref, class, grade);

    println!("Grade added to {}.", student_ref.name);
}

// Pretty‑print all students and their grades
fn show_all_students(students: &Vec<Student>) {
    if students.is_empty() {
        println!("No students to display.");
        return;
    }

    for s in students.iter() {
        println!("\nStudent: {}", s.name);
        for record in &s.records {
            // make it look nice with class left‑justified, grade two decimals
            println!(
                "  Class: {:<15} Grade: {:.2}",
                record.class_name,
                record.grade
            );
        }
    }
}
