enum Shape {
    Circle(f64),
    Square(f64),
    Rectangle(f64, f64)
}

fn calculate_area(shape: Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Square(side) => side * side,
        Shape::Rectangle(l, w) => l*w
    }
}

fn pattern_matching() {
    // Create instancs of different shapes
    let circle = Shape::Circle(5.0);
    let square = Shape::Square(325.0);
    let rectangle = Shape::Rectangle(43.0, 7.0);

    // Calculate and print the areas
    println!("Area of circle: {}", calculate_area(circle));
    println!("Area of square: {}", calculate_area(square));
    println!("Area of rectangle: {}", calculate_area(rectangle));
}