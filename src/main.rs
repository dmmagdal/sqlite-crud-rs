use rusqlite::{Connection, Result, params};

#[derive(Debug)]
struct Student {
    id: i32,
    name: String,
    course_name: String,
    year: i32,
    semester: String,
}


// Create the "registrar" table if it doesn't already exist.
fn create_table(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS registrar (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            course_name TEXT NOT NULL,
            year INTEGER NOT NULL,
            semester TEXT NOT NULL
        )",
        [], // No parameters needed.
    )?;
    Ok(())
}


// CRUD functions
// Insert a new student using the parameterized inputs to prevent SQL injection.
fn create_student(conn: &Connection, name: &str, id: i32, course_name: &str, year: i32, semester: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO registrar (id, name, course_name, year, semester) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![&id, &name, &course_name, &year, &semester],
    )?;
    Ok(())
}


// Retrieve all records from the registrar table.
fn read_all_students(conn: &Connection) -> Result<Vec<Student>> {
    let mut stmt = conn.prepare("SELECT id, name, course_name, year, semester FROM registrar")?;
    let student_iter = stmt.query_map([], |row| {
        Ok(Student {
            id: row.get(0)?,
            name: row.get(1)?,
            course_name: row.get(2)?,
            year: row.get(3)?,
            semester: row.get(4)?,
        })
    })?;
    let students: Vec<Student> = student_iter.collect::<Result<Vec<_>, _>>()?;
    Ok(students)
}


// Helper to fetch a single student by their id.
fn read_student_by_id(conn: &Connection, id: i32) -> Result<Student> {
    let mut stmt = conn.prepare("SELECT id, name, course_name, year, semester FROM registrar WHERE id = ?1")?;
    let student = stmt.query_row([&id], |row| {
        Ok(Student {
            id: row.get(0)?,
            name: row.get(1)?,
            course_name: row.get(2)?,
            year: row.get(3)?,
            semester: row.get(4)?,
        })
    })?;
    Ok(student)
}


// Update the course name of a student based on their id, year, and semester.
fn update_student_course(conn: &Connection, id: i32, new_course_name: &str, year: i32, semester: &str) -> Result<()> {
    let rows_affected = conn.execute(
        "UPDATE registrar SET course_name = ?1 WHERE id = ?2 AND year = ?3 AND semester = ?4", 
        params![&new_course_name, &id, &year, &semester]
    )?;
    println!("Updated {} rows for student with id {} to new course '{}'", rows_affected, id, new_course_name);
    Ok(())
}


// Remove a stident from the database by their id.
fn delete_student(conn: &Connection, id: i32) -> Result<()> {
    let rows_affected = conn.execute(
        "DELETE FROM registrar WHERE id = ?1", 
        [&id]
    )?;
    println!("Deleted {} record(s) with id {}", rows_affected, id);
    Ok(())
}


fn main() -> Result<()>{
    // Connect to in-memory database (changes lost when program ends). To save to file,
    // use Connection::Open("registrar.db"));
    let conn = Connection::open_in_memory()?;
    // let conn = Connection::Open("registrar.db")?;

    // Create the table.
    create_table(&conn)?;

    // Create (insert) a student.
    println!("Creating Records");
    create_student(&conn, "Alice Smith", 101, "Computer Science", 2026, "Fall")?;
    create_student(&conn, "Bob Jones", 102, "Data Science", 2026, "Spring")?;
    println!();

    // Read (select) all students.
    println!("Reading Records");
    let students = read_all_students(&conn)?;
    for student in &students {
        // println!("{:?}", student);
        println!("ID: {}, Name: {}, Course: {}, Year: {}, Semester: {}", student.id, student.name, student.course_name, student.year, student.semester);
    }
    println!();

    // Update a student's course.
    println!("Updating Alice's Course");
    update_student_course(&conn, 101, "Software Engineering", 2026, "Fall")?;
    println!();

    // Verify update.
    let alice = read_student_by_id(&conn, 101)?;
    println!("Updated Alice: {:?}", alice);
    println!();

    // Delete a student.
    println!("Deleting Bob's Record");
    delete_student(&conn, 102)?;
    println!();

    // Final verification.
    println!("Final Database State");
    let final_students = read_all_students(&conn)?;
    for student in &final_students {
        // println!("{:?}", student);
        println!("ID: {}, Name: {}, Course: {}, Year: {}, Semester: {}", student.id, student.name, student.course_name, student.year, student.semester);
    }

    Ok(())
}
