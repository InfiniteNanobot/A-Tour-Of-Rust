trait Person {
    fn name(&self) -> &str;
}

trait Student: Person {
    fn university(&self) -> &str;
}

trait Programmer {
    fn favorite_language(&self) -> &str;
}

trait ComputerScienceStudent: Student + Programmer {
    fn git_username(&self) -> &str;
}

fn greeting(student: &dyn ComputerScienceStudent) -> String {
    format!(
        "{} studies at {}, likes {}, and uses {}",
        student.name(),
        student.university(),
        student.favorite_language(),
        student.git_username()
    )
}

struct StudentInfo {
    name: String,
    university: String,
    language: String,
    username: String,
}

impl Person for StudentInfo {
    fn name(&self) -> &str { &self.name }
}
impl Student for StudentInfo {
    fn university(&self) -> &str { &self.university }
}
impl Programmer for StudentInfo {
    fn favorite_language(&self) -> &str { &self.language }
}
impl ComputerScienceStudent for StudentInfo {
    fn git_username(&self) -> &str { &self.username }
}

fn main() {
    let student = StudentInfo {
        name: "Alice".into(),
        university: "MIT".into(),
        language: "Rust".into(),
        username: "alice_codes".into(),
    };
    println!("{}", greeting(&student));
}
