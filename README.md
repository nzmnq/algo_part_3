# Лабораторна робота №9: Програмування вкладених циклів. Дії над векторами й матрицями мовою Rust

**Дисципліна:** Алгоритмізація та програмування, частина 3  
**Тема:** Програмування вкладених циклів. Дії над векторами й матрицями мовою Rust (Третя лабораторна робота мовою Rust)  
**Варіант:** 8  
**Студент:** Доскочинський Н. С. (гр. ІР-22)  
**Викладач:** Сиротюк С. В.  

---

## 🎯 Мета роботи

- Опанувати практичні навички програмування багаторівневих вкладених циклів у сучасній системній мові **Rust**.
- Засвоїти роботу з багатовимірними динамічними масивами за допомогою векторів `Vec<Vec<f64>>` та одномірних векторів `Vec<f64>`.
- Реалізувати алгоритми базових операцій матричної та векторної алгебри (множення матриць, множення матриці на вектор, масштабування на скаляр, додавання матриць і векторів) **без використання зовнішніх математичних бібліотек** (для отримання максимальної академічної оцінки 5 балів).
- Скласти модульну програму для поетапного обчислення комплексного виразу $(3F^2 + 2C)(2z + 3y)$ за індивідуальним Варіантом 8.
- Дослідити часову складність матричних алгоритмів ($O(n^3)$ для множення матриць, $O(n^2)$ для множення матриці на вектор) та переваги безпеки мови Rust при роботі з динамічною пам'яттю.

---

## 📋 Варіант завдання (Варіант 8)

> **Умова:** Обчислити значення матрично-векторного виразу:
> $$(3F^2 + 2C)(2z + 3y)$$
> де $F, C$ — квадратні матриці розмірності $4 \times 4$, а $z, y$ — вектори-стовпці розмірності $4 \times 1$. Дії виконати без використання стандартних чи сторонніх математичних бібліотек.

### Вихідні дані:
- **Матриця $F$ ($4 \times 4$):**
  $$\begin{pmatrix} -1.0 & 1.0 & 0.0 & -1.0 \\ 2.0 & 1.0 & -2.0 & 0.0 \\ -1.0 & 0.0 & 0.0 & 2.0 \\ 1.0 & -2.0 & 4.0 & 1.0 \end{pmatrix}$$

- **Матриця $C$ ($4 \times 4$):**
  $$\begin{pmatrix} 3.0 & 0.0 & -1.0 & -1.0 \\ 2.0 & -1.0 & 1.0 & -3.0 \\ 1.0 & 1.0 & -2.0 & 3.0 \\ 1.0 & 2.0 & -2.0 & 1.0 \end{pmatrix}$$

- **Вектор $z$ ($4 \times 1$):**
  $$\begin{pmatrix} 0.0 \\ 4.0 \\ -3.0 \\ -1.0 \end{pmatrix}$$

- **Вектор $y$ ($4 \times 1$):**
  $$\begin{pmatrix} 2.0 \\ 5.0 \\ -1.0 \\ -2.0 \end{pmatrix}$$

---

## 📐 Покроковий математичний алгоритм

1. $F^2 = F \times F$ — множення матриці $F$ самої на себе ($O(n^3)$).
2. $3F^2 = 3 \cdot F^2$ — масштабування матриці на скаляр 3.
3. $2C = 2 \cdot C$ — масштабування матриці $C$ на скаляр 2.
4. $M_1 = 3F^2 + 2C$ — перша матрична дужка (додавання матриць $4 \times 4$).
5. $2z = 2 \cdot z$ — масштабування вектора $z$ на скаляр 2.
6. $3y = 3 \cdot y$ — масштабування вектора $y$ на скаляр 3.
7. $V_1 = 2z + 3y$ — друга векторна дужка (додавання векторів $4 \times 1$).
8. $R = M_1 \times V_1$ — шуканий результат: добуток матриці $M_1$ на вектор $V_1$ ($O(n^2)$).

---

## 💻 Архітектура та сирцевий код програми ([src/main.rs](src/main.rs))

```rust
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
```

---

## 🚀 Збирання та запуск проекту

### За допомогою Cargo:
```bash
cargo run
```

### За допомогою безпосередньої компіляції `rustc`:
```bash
rustc src/main.rs -o main
./main
```

---

## 📊 Результати розрахунків та верифікація

```text
nazar@mac algo_part_3 % cargo run
   Compiling algo_part_3_lab9 v0.1.0 (/Users/nazardoskochynskyy/algo_part_3)
    Finished `dev` profile [unoptimized + debuginfo] in 0.45s
     Running `target/debug/algo_part_3_lab9`
Матриця F:
  [   -1.0,    1.0,    0.0,   -1.0 ]
  [    2.0,    1.0,   -2.0,    0.0 ]
  [   -1.0,    0.0,    0.0,    2.0 ]
  [    1.0,   -2.0,    4.0,    1.0 ]

Матриця C:
  [    3.0,    0.0,   -1.0,   -1.0 ]
  [    2.0,   -1.0,    1.0,   -3.0 ]
  [    1.0,    1.0,   -2.0,    3.0 ]
  [    1.0,    2.0,   -2.0,    1.0 ]

Вектор z:
  [    0.0,    4.0,   -3.0,   -1.0 ]^T

Вектор y:
  [    2.0,    5.0,   -1.0,   -2.0 ]^T

F^2:
  [    2.0,    2.0,   -6.0,    0.0 ]
  [    2.0,    3.0,   -2.0,   -6.0 ]
  [    3.0,   -5.0,    8.0,    3.0 ]
  [   -8.0,   -3.0,    8.0,    8.0 ]

3*F^2:
  [    6.0,    6.0,  -18.0,    0.0 ]
  [    6.0,    9.0,   -6.0,  -18.0 ]
  [    9.0,  -15.0,   24.0,    9.0 ]
  [  -24.0,   -9.0,   24.0,   24.0 ]

2*C:
  [    6.0,    0.0,   -2.0,   -2.0 ]
  [    4.0,   -2.0,    2.0,   -6.0 ]
  [    2.0,    2.0,   -4.0,    6.0 ]
  [    2.0,    4.0,   -4.0,    2.0 ]

3*F^2 + 2*C:
  [   12.0,    6.0,  -20.0,   -2.0 ]
  [   10.0,    7.0,   -4.0,  -24.0 ]
  [   11.0,  -13.0,   20.0,   15.0 ]
  [  -22.0,   -5.0,   20.0,   26.0 ]

2*z:
  [    0.0,    8.0,   -6.0,   -2.0 ]^T

3*y:
  [    6.0,   15.0,   -3.0,   -6.0 ]^T

2*z + 3*y:
  [    6.0,   23.0,   -9.0,   -8.0 ]^T

Результуючий вектор R = (3*F^2 + 2*C)*(2*z + 3*y):
  [  406.0,  449.0, -533.0, -635.0 ]^T
R[0] = 406.0
R[1] = 449.0
R[2] = -533.0
R[3] = -635.0
```

### Зведена таблиця результатів:

| Індекс $i$ | Аналітичний розрахунок $R[i] = \sum_{j=0}^3 (M_1)_{ij} (V_1)_j$ | Значення |
| :-: | :--- | :-: |
| $R[0]$ | $12 \cdot 6 + 6 \cdot 23 + (-20) \cdot (-9) + (-2) \cdot (-8) = 72 + 138 + 180 + 16$ | **406.0** |
| $R[1]$ | $10 \cdot 6 + 7 \cdot 23 + (-4) \cdot (-9) + (-24) \cdot (-8) = 60 + 161 + 36 + 192$ | **449.0** |
| $R[2]$ | $11 \cdot 6 + (-13) \cdot 23 + 20 \cdot (-9) + 15 \cdot (-8) = 66 - 299 - 180 - 120$ | **-533.0** |
| $R[3]$ | $(-22) \cdot 6 + (-5) \cdot 23 + 20 \cdot (-9) + 26 \cdot (-8) = -132 - 115 - 180 - 208$ | **-635.0** |

---

## 📄 Файл звіту
- **[Звіт_Лабораторна_робота_9.docx](Звіт_Лабораторна_робота_9.docx)** — офіційний звіт за стандартами кафедри ІКТА НУ «Львівська політехніка».
