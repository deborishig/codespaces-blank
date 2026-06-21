fn main() {

    struct Deborishi {
        last_name: String,
        age: u32,
        profession: String,
    }

    trait DeborishiTrait {
        fn get_last_name(&self) -> &str;
        fn get_age(&self) -> u32;
        fn get_profession(&self) -> &str;
    }

    impl DeborishiTrait for Deborishi {
        fn get_last_name(&self) -> &str {
            &self.last_name
        }

        fn get_age(&self) -> u32 {
            self.age
        }

        fn get_profession(&self) -> &str {
            &self.profession
        }                   
    }

    let deborishi = Deborishi {
        last_name: "Ganguly".into(),
        age: 30,
        profession: "Developer".into(),
    };

    println!("Name: {}, Age: {}, Profession: {}", deborishi.last_name, deborishi.age, deborishi.profession);
}
