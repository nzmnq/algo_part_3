fn multiply_matrices(a: &Vec<Vec<f64>>, b: &Vec<Vec<f64>>) -> Vec<Vec<f64>> {
    let rows_a = a.len();
    let cols_a = a[0].len();
    let rows_b = b.len();
    let cols_b = b[0].len();

    if cols_a != rows_b {
        panic!("Неможливо перемножити матриці: кількість стовпців A повинна дорівнювати кількості рядків B");
    }

    let mut result = vec![vec![0.0; cols_b]; rows_a];
    for i in 0..rows_a {
        for j in 0..cols_b {
            for k in 0..cols_a {
                result[i][j] += a[i][k] * b[k][j];
            }
        }
    }
    result
}

fn multiply_matrix_vector(matrix: &Vec<Vec<f64>>, vector: &Vec<f64>) -> Vec<f64> {
    let m = matrix.len();
    let n = vector.len();

    if m == 0 || n == 0 || matrix[0].len() != n {
        panic!("Розмірності матриці та вектора несумісні для множення.");
    }

    let mut result = vec![0.0; m];
    for i in 0..m {
        for j in 0..n {
            result[i] += matrix[i][j] * vector[j];
        }
    }
    result
}

fn scale_matrix(scalar: f64, matrix: &Vec<Vec<f64>>) -> Vec<Vec<f64>> {
    let rows = matrix.len();
    let cols = matrix[0].len();
    let mut result = vec![vec![0.0; cols]; rows];
    for i in 0..rows {
        for j in 0..cols {
            result[i][j] = scalar * matrix[i][j];
        }
    }
    result
}

fn add_matrices(a: &Vec<Vec<f64>>, b: &Vec<Vec<f64>>) -> Vec<Vec<f64>> {
    let rows = a.len();
    let cols = a[0].len();
    let mut result = vec![vec![0.0; cols]; rows];
    for i in 0..rows {
        for j in 0..cols {
            result[i][j] = a[i][j] + b[i][j];
        }
    }
    result
}

fn scale_vector(scalar: f64, vector: &Vec<f64>) -> Vec<f64> {
    let mut result = vec![0.0; vector.len()];
    for i in 0..vector.len() {
        result[i] = scalar * vector[i];
    }
    result
}

fn add_vectors(a: &Vec<f64>, b: &Vec<f64>) -> Vec<f64> {
    let mut result = vec![0.0; a.len()];
    for i in 0..a.len() {
        result[i] = a[i] + b[i];
    }
    result
}

fn print_matrix(name: &str, matrix: &Vec<Vec<f64>>) {
    println!("{}:", name);
    for row in matrix {
        print!("  [");
        for (j, val) in row.iter().enumerate() {
            print!("{:>7.1}", val);
            if j + 1 < row.len() {
                print!(",");
            }
        }
        println!(" ]");
    }
}

fn print_vector(name: &str, vector: &Vec<f64>) {
    println!("{}:", name);
    print!("  [");
    for (j, val) in vector.iter().enumerate() {
        print!("{:>7.1}", val);
        if j + 1 < vector.len() {
            print!(",");
        }
    }
    println!(" ]^T");
}

fn main() {
    let f_mat = vec![
        vec![-1.0,  1.0,  0.0, -1.0],
        vec![ 2.0,  1.0, -2.0,  0.0],
        vec![-1.0,  0.0,  0.0,  2.0],
        vec![ 1.0, -2.0,  4.0,  1.0],
    ];

    let c_mat = vec![
        vec![ 3.0,  0.0, -1.0, -1.0],
        vec![ 2.0, -1.0,  1.0, -3.0],
        vec![ 1.0,  1.0, -2.0,  3.0],
        vec![ 1.0,  2.0, -2.0,  1.0],
    ];

    let z_vec = vec![0.0, 4.0, -3.0, -1.0];
    let y_vec = vec![2.0, 5.0, -1.0, -2.0];

    print_matrix("Матриця F", &f_mat);
    println!();
    print_matrix("Матриця C", &c_mat);
    println!();
    print_vector("Вектор z", &z_vec);
    println!();
    print_vector("Вектор y", &y_vec);
    println!();

    let f2 = multiply_matrices(&f_mat, &f_mat);
    print_matrix("F^2", &f2);
    println!();

    let three_f2 = scale_matrix(3.0, &f2);
    print_matrix("3*F^2", &three_f2);
    println!();

    let two_c = scale_matrix(2.0, &c_mat);
    print_matrix("2*C", &two_c);
    println!();

    let m1 = add_matrices(&three_f2, &two_c);
    print_matrix("3*F^2 + 2*C", &m1);
    println!();

    let two_z = scale_vector(2.0, &z_vec);
    print_vector("2*z", &two_z);
    println!();

    let three_y = scale_vector(3.0, &y_vec);
    print_vector("3*y", &three_y);
    println!();

    let v1 = add_vectors(&two_z, &three_y);
    print_vector("2*z + 3*y", &v1);
    println!();

    let r = multiply_matrix_vector(&m1, &v1);
    print_vector("Результуючий вектор R = (3*F^2 + 2*C)*(2*z + 3*y)", &r);
    for (i, val) in r.iter().enumerate() {
        println!("R[{}] = {:.1}", i, val);
    }
}
