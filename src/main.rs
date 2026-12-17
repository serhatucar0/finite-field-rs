// Asal p için sonlu cisim elemanı: F_p
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FieldElement {
    value: u64,
    prime: u64,
}

impl FieldElement {
    // Yeni bir eleman oluştur (value'yu mod p'ye indirger)
    fn new(value: u64, prime: u64) -> Self {
        FieldElement {
            value: value % prime,
            prime,
        }
    }

    // İki elemanın aynı cisimde (aynı asal p'de) olup olmadığını kontrol et
    fn check_same_field(&self, other: &FieldElement) {
        if self.prime != other.prime {
            panic!("Farkli sonlu cisimlerde islem yapilamaz! ({} vs {})", self.prime, other.prime);
        }
    }

    // Toplama: (a + b) mod p
    fn add(self, other: FieldElement) -> FieldElement {
        self.check_same_field(&other);
        FieldElement::new(self.value + other.value, self.prime)
    }

    // Çıkarma: (a - b) mod p (negatif olmasın diye + p eklenir)
    fn sub(self, other: FieldElement) -> FieldElement {
        self.check_same_field(&other);
        let result = (self.value + self.prime - other.value) % self.prime;
        FieldElement::new(result, self.prime)
    }

    // Çarpma: (a * b) mod p
    fn mul(self, other: FieldElement) -> FieldElement {
        self.check_same_field(&other);
        FieldElement::new(self.value * other.value, self.prime)
    }

    // Hızlı modüler üs alma (Binary Exponentiation): a^exp mod p
    fn pow(self, mut exp: u64) -> FieldElement {
        let mut base = self.value % self.prime;
        let mut result = 1u64;

        while exp > 0 {
            if exp % 2 == 1 {
                result = (result * base) % self.prime;
            }
            base = (base * base) % self.prime;
            exp /= 2;
        }

        FieldElement::new(result, self.prime)
    }

    // Fermat'nın Küçük Teoremi ile çarpımsal ters: a^(p-2) mod p
    fn inv(self) -> FieldElement {
        if self.value == 0 {
            panic!("0 elemaninin carpimsal tersi yoktur!");
        }
        self.pow(self.prime - 2)
    }

    // Bölme: a / b = a * b^(-1) mod p
    fn div(self, other: FieldElement) -> FieldElement {
        self.check_same_field(&other);
        self.mul(other.inv())
    }
}

fn main() {
    let p = 17; // F_17 sonlu cismi
    let a = FieldElement::new(7, p);
    let b = FieldElement::new(12, p);

    println!("Sonlu Cisim: F_{}", p);
    println!("a = {}, b = {}", a.value, b.value);
    println!("a + b = {}", a.add(b).value);
    println!("a - b = {}", a.sub(b).value);
    println!("a * b = {}", a.mul(b).value);
    println!("a^3   = {}", a.pow(3).value);
    println!("b^-1  = {}", b.inv().value);
    println!("a / b = {}", a.div(b).value);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_sub_mul() {
        let p = 17;
        let a = FieldElement::new(7, p);
        let b = FieldElement::new(12, p);

        assert_eq!(a.add(b).value, 2);  // (7 + 12) mod 17 = 2
        assert_eq!(a.sub(b).value, 12); // (7 - 12) mod 17 = 12
        assert_eq!(a.mul(b).value, 16); // (7 * 12) mod 17 = 84 mod 17 = 16
    }

    #[test]
    fn test_pow_inv_div() {
        let p = 17;
        let a = FieldElement::new(7, p);
        let b = FieldElement::new(12, p);

        // b * b^-1 = 1 mod p
        assert_eq!(b.mul(b.inv()).value, 1);

        // (a / b) * b = a mod p
        assert_eq!(a.div(b).mul(b).value, a.value);
    }
}