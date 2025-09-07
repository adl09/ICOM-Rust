/*
1. Un algoritmo para saber si un número es divisible por 7 consiste en multiplicar por 2 el dígito de las unidades y el resultado se resta al número que forman las cifras restantes. Si el resultado es divisible por siete, el número original lo es. Este proceso se repite hasta llegar a un número de un solo dígito (puede ser negativo). El número original es divisible por siete si se obtiene -7, 0, o 7. Realice una función que usando este algoritmo retorne verdadero o falso indicando la divisibilidad del argumento recibido. El prototipo de la función deberá ser:
*/

fn es_divisible_por_7(nro: i32) -> bool {
    // Casos base
    if nro == 0 || nro == 7 || nro == -7 {
        return true;
    } else if nro.abs() < 10 {
        return false;
    }
    // Caso recursivo
    let unidades = nro % 10;
    let resto = nro / 10;
    let nuevo_nro = resto - 2 * unidades;
    es_divisible_por_7(nuevo_nro)
}

fn main() {
}

// To run the function, use `cargo test --bin P7E1`
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_divisible_por_7() {
        assert!(es_divisible_por_7(14));
        assert!(es_divisible_por_7(343));
        assert!(es_divisible_por_7(-7));
        assert!(es_divisible_por_7(0));
        assert!(es_divisible_por_7(7));
    }

    #[test]
    fn test_no_divisible_por_7() {
        assert!(!es_divisible_por_7(10));
        assert!(!es_divisible_por_7(15));
        assert!(!es_divisible_por_7(100));
        assert!(!es_divisible_por_7(-8));
    }
}

