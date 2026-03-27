//Algoritmos y Estructuras de Datos 
// Programa de Inventario en Rust 
// tipos algebraicos, traits, pattern matching, iteradores, closures
//Iván Roblero
 
#[derive(Debug)]
enum Categoria {
    Electronica,
    Comida { perecedero: bool },
    Ropa,
}
 
#[derive(Debug)]
struct Producto {
    nombre: String,
    precio: f64,
    stock: u32,
    categoria: Categoria,
}
 
// busca un producto por nombre, retorna Option
fn buscar(inv: &[Producto], nombre: &str) -> Option<usize> {
    inv.iter().position(|p| p.nombre == nombre)
}
 
// intenta vender, retorna Result
fn vender(p: &mut Producto, cantidad: u32) -> Result<(), String> {
    if p.stock < cantidad {
        return Err(format!("no hay suficiente stock, solo hay {}", p.stock));
    }
    p.stock -= cantidad;
    Ok(())
}
 
// trait para describir cualquier producto
trait Info {
    fn info(&self) -> String;
}
 
impl Info for Producto {
    fn info(&self) -> String {
        let cat = match &self.categoria {
            Categoria::Electronica                    => "electronica",
            Categoria::Ropa                           => "ropa",
            Categoria::Comida { perecedero: true  }  => "comida perecedera",
            Categoria::Comida { perecedero: false }  => "comida no perecedera",
        };
        format!("{} | {} | Q{:.2} | stock: {}", self.nombre, cat, self.precio, self.stock)
    }
}
 
// impuesto segun categoria
fn calcular_impuesto(p: &Producto) -> f64 {
    match &p.categoria {
        Categoria::Electronica                    => p.precio * 0.12,
        Categoria::Ropa                           => p.precio * 0.05,
        Categoria::Comida { perecedero: true  }  => 0.0,
        Categoria::Comida { perecedero: false }  => p.precio * 0.02,
    }
}
 
// clasifica el nivel de stock
fn nivel_stock(p: &Producto) -> &str {
    match p.stock {
        0      => "SIN STOCK",
        1..=5  => "stock bajo",
        6..=20 => "stock ok",
        _      => "stock alto",
    }
}
 
// funcion que retorna un closure para aplicar descuento
fn descuento(pct: f64) -> impl Fn(f64) -> f64 {
    move |precio| precio * (1.0 - pct / 100.0)
}
 
fn main() {
    let mut inventario: Vec<Producto> = vec![
        Producto {
            nombre: String::from("Pepsi 500ml"),
            precio: 8.50,
            stock: 30,
            categoria: Categoria::Comida { perecedero: true },
        },
        Producto {
            nombre: String::from("Doritos"),
            precio: 12.0,
            stock: 4,
            categoria: Categoria::Comida { perecedero: false },
        },
        Producto {
            nombre: String::from("Audifonos JBL"),
            precio: 350.0,
            stock: 3,
            categoria: Categoria::Electronica,
        },
        Producto {
            nombre: String::from("Camisa polo"),
            precio: 85.0,
            stock: 10,
            categoria: Categoria::Ropa,
        },
        Producto {
            nombre: String::from("Cable USB-C"),
            precio: 45.0,
            stock: 0,
            categoria: Categoria::Electronica,
        },
    ];
 
    // listar inventario
    println!("--- inventario ---");
    for p in inventario.iter() {
        println!("{}", p.info());
        println!("  nivel: {} | impuesto: Q{:.2}", nivel_stock(p), calcular_impuesto(p));
    }
 
    // iteradores: valor total, promedio, mas caro
    let valor_total: f64 = inventario
        .iter()
        .fold(0.0, |acc, p| acc + p.precio * p.stock as f64);
 
    let promedio: f64 = inventario.iter().map(|p| p.precio).sum::<f64>()
        / inventario.len() as f64;
 
    let mas_caro = inventario
        .iter()
        .max_by(|a, b| a.precio.partial_cmp(&b.precio).unwrap());
 
    let sin_stock = inventario.iter().filter(|p| p.stock == 0).count();
 
    println!("\n--- resumen ---");
    println!("valor total: Q{:.2}", valor_total);
    println!("precio promedio: Q{:.2}", promedio);
    println!("producto mas caro: {}", mas_caro.map(|p| p.nombre.as_str()).unwrap_or("ninguno"));
    println!("productos sin stock: {}", sin_stock);
 
    // closures: descuentos
    let desc_10 = descuento(10.0);
    let desc_25 = descuento(25.0);
 
    println!("\n--- descuentos en audifonos JBL ---");
    println!("10% off: Q{:.2}", desc_10(350.0));
    println!("25% off: Q{:.2}", desc_25(350.0));
 
    // venta con Result
    println!("\n--- venta ---");
    if let Some(idx) = buscar(&inventario, "Pepsi 500ml") {
        match vender(&mut inventario[idx], 5) {
            Ok(())  => println!("venta ok, stock restante: {}", inventario[idx].stock),
            Err(e)  => println!("error: {}", e),
        }
    }
 
    // venta que falla
    if let Some(idx) = buscar(&inventario, "Audifonos JBL") {
        match vender(&mut inventario[idx], 10) {
            Ok(())  => println!("venta ok"),
            Err(e)  => println!("error: {}", e),
        }
    }
 
    // ordenar por precio con closure
    inventario.sort_by(|a, b| a.precio.partial_cmp(&b.precio).unwrap());
 
    println!("\n--- productos ordenados por precio ---");
    for p in inventario.iter() {
        println!("  {}", p.info());
    }
}