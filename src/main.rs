use std::{env::{self, Args}, string};

use image::{GenericImageView, Pixel};

fn main(){
    let args:Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprint!("usage: dingus run --<image path here>");
        return;
    }
    let image_path = &args[1];
    let img = image::open(image_path)
    .expect("cant open image");
    let (width, height) = img.dimensions();
    let drawing_characters = "@%#*+=-:. ";
    for y in (0..height).step_by(2){
        for x in (0..width).step_by(1) {
            let pixel = img.get_pixel(x, y).to_rgb();
            let brightness = (
                0.2126 * pixel[0] as f32 +
                0.7152 * pixel[1] as f32 +
                0.0722 * pixel[2] as f32)/255.0;
            let index = (brightness * (drawing_characters.len()-1) as f32) as usize;
            let ch = drawing_characters.chars().nth(index).unwrap();
            print!("{}", ch);
        }
        println!()
    }
}