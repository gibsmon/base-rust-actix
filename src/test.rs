// 
// 
// pub struct Macan;
// pub struct Cat;
// 
// trait Animal {
//     fn speak(&self);
// }
// 
// impl Animal for Macan {
//     fn speak(&self) {
//         println!("Woof!");
//     }
// }
// 
// impl Animal for Cat {
//     fn speak(&self) {
//         println!("Meow!");
//     }
// }
// 
// pub fn make_speak(animal: &dyn Animal) {
//     animal.speak();
// }