struct Point<T> {
    x: T,
    y: T,
}

struct Person {
    fullname: String,
    address: String,
}

struct Hi<T: CanSayHello> {
    value: T,
}

trait GetValue<T> {
    fn get_value(&self) -> &T;
}

trait GetValue2<T>
where
    T: PartialOrd,
{
    fn get_value2(&self) -> &T;
}
// "Untuk setiap tipe T yang mengimplementasikan PartialOrd, implementasikan trait GetValue2<T> untuk struct Point<T>"

enum Value<T> {
    NONE,
    VALUE(T),
}

impl<T> Point<T> {
    fn get_x(&self) -> &T {
        &self.x
    }
    fn get_y(&self) -> &T {
        &self.y
    }
}

impl GetValue<f64> for Point<f64> {
    fn get_value(&self) -> &f64 {
        &self.x
    }
}

impl<T> GetValue2<T> for Point<T>
where
    T: PartialOrd,
{
    fn get_value2(&self) -> &T {
        &self.y
    }
}

// generict type bound
fn print_value<T: std::fmt::Display>(value: T) {
    println!("{}", value);
}
// artinya “Parameter T bisa tipe apa pun, selama dia mengimplementasikan trait Display.”
// Kalau T nggak punya trait itu, Rust bakal error waktu compile.

// generic function
fn min<T: PartialOrd>(value1: T, value2: T) -> T {
    if value1 < value2 { value1 } else { value2 }
}
// PartialOrd adalah trait di Rust yang memungkinkan suatu tipe bisa dibandingkan dengan operator perbandingan biasa, seperti: >   <   >=   <= Jadi kalau suatu tipe mengimplementasikan PartialOrd, artinya: Tipe itu bisa dilakukan pembandingan sebagian (partial ordering) antar nilainya.

trait CanSayHello {
    fn greeting(&self) -> String;
    fn greeting_to(&self, name: &str) -> String;
}

impl CanSayHello for Person {
    fn greeting(&self) -> String {
        format!(
            "Haloo nama saya {} saya tinggal di {}",
            self.fullname, self.address
        )
    }
    fn greeting_to(&self, name: &str) -> String {
        format!("Halo jugaa {}, nama saya {}", name, self.fullname)
    }
}

fn main() {
    let integer = Point::<i32> { x: 5, y: 10 };
    let float = Point::<f64> { x: 5.5, y: 21.4 };

    println!("Integer x: {}, y: {}", integer.x, integer.y);
    println!("Float x: {}, y: {}", float.x, float.y);

    // construct and use NONE to avoid the "variant never constructed" warning
    let none_value: Value<i32> = Value::NONE;
    match none_value {
        Value::NONE => {
            println!("none (constructed)");
        }
        Value::VALUE(v) => {
            println!("Value: {}", v);
        }
    }

    let value: Value<i32> = Value::<i32>::VALUE(10);
    match value {
        Value::NONE => {
            println!("none");
        }
        Value::VALUE(value) => {
            println!("Sepuluh: {}", value);
        }
    }

    print_value("Haloooo generic bound");

    let person = Person {
        fullname: String::from("Fuad"),
        address: String::from("Bandung"),
    };
    person.greeting();
    person.greeting_to("Budi");

    let hi = Hi::<Person> {
        value: Person {
            fullname: String::from("Juanda"),
            address: String::from("Bogor"),
        },
    };

    println!("{}", hi.value.greeting_to("Eko"));

    let min_generic: i32 = min(10, 8);
    println!("{} min generic", min_generic);

    let point: Point<f64> = Point { x: 9.5, y: 10.3 };
    println!("get X: {}", point.get_x());
    println!("get Y: {}", point.get_y());
    println!("get value {}", point.get_value());
    println!("get value 2 {}", point.get_value2());
}

// Generic
// Generic merupakan fitur dimana kita bisa membuat function, struct, enum, method, dan trait yang tipe datanya bisa diubah ketika digunakan.
// Fitur ini sangat berguna ketika memang kita ingin membuat sebuah kode yang generic / general untuk berbagai tipe data, sehingga kita tidak perlu tentukan dari awal tipe data yang ingin kita gunakan
// Kita akan coba fitur generic ini di berbagai lokasi yang bisa dilakukan di Rust

// Generic di Struct
// Ketika membuat generic di Struct, kita bisa tambahkan tipe data generic setelah nama Struct menggunakan tanda <> (diamond), dimana di dalam tanda diamond tersebut, kita sebutkan nama-nama tipe data generic nya
// Tipe data generic bisa lebih dari satu, tinggal gunakan , (koma) sebagai pemisah tipe data generic nya
// Biasanya nama tipe data generic hanya menggunakan satu huruf kapital

// Generic di enum
// Sama seperti Struct, di Enum juga bisa menggunakan generic type setelah nama Enum nya

// Generic type bound
// Saat kita membuat generic type, kita bisa memberi batasan type yang diperbolehkan,
// Generic type bound di Rust digunakan untuk membatasi tipe generic T agar memenuhi syarat tertentu (biasanya punya trait tertentu).
// Caranya kita bisa gunakan : (titik dua) diikuti dengan Trait
// Artinya, generic type yang diperbolehkan hanyalah implementasi dari Trait tersebut
// Jika ingin menggunakan multiple Trait, seperti biasa kita bisa gunakan + (plus)
// Rust Generic Bound → “Boleh masuk kalau kamu punya kemampuan tertentu” (trait-based).

// generict function
// Ketika membuat generic di function, kita bisa tambahkan tipe data generic setelah nama function

// Generic di method
// Ketika membuat generic di method, kita bisa tambahkan tipe data generic setelah kata kunci impl, yang secara otomatis bisa digunakan di semua method
// Atau jika hanya khusus untuk method tertentu, kita bisa tambahkan generic type seperti pada function

// Generic di trait
// Saat kita membuat Trait, kita juga bisa menambahkan generic type
// Saat kita membuat generic type di Trait, secara otomatis kita akan memaksa implementasi Trait tersebut harus menggunakan generic type di implementasi

// Where clause
// Sebelumnya saat menggunakan type bound, kita akan menggunakan : (titik dua) diikuti dengan Trait
// Ada cara yang lain untuk menambahkan type bound, caranya menggunakan kata kunci where
// Ini akan lebih mudah dibaca ketika type bound sangat banyak

// default type generict, tinggal kasih = nama_type aja, misal ada struct User<T = Customer> {}, jika T tidak ditentukan, maka T = Customer
