//! Générateur pseudo-aléatoire déterministe (SplitMix64), sans dépendance externe.

/// Générateur déterministe à graine fixe.
///
/// Deux instances initialisées avec la même graine produisent exactement la même
/// suite de valeurs sur toutes les architectures (natif et WebAssembly).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generateur {
    etat: u64,
}

impl Generateur {
    /// Crée un générateur à partir d'une graine arbitraire.
    pub fn nouveau(graine: u64) -> Self {
        Self { etat: graine }
    }

    /// Produit le prochain entier `u64`.
    pub fn suivant_u64(&mut self) -> u64 {
        self.etat = self.etat.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.etat;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Produit un entier uniforme dans `0..borne`. Retourne `0` si `borne == 0`.
    pub fn entre_usize(&mut self, borne: usize) -> usize {
        if borne == 0 {
            return 0;
        }
        (self.suivant_u64() % (borne as u64)) as usize
    }

    /// Produit un flottant uniforme dans `[0.0, 1.0)`.
    pub fn flottant_01(&mut self) -> f32 {
        // Utilise les 24 bits de poids fort pour une mantisse f32 exacte et portable.
        let mantisse = (self.suivant_u64() >> 40) as u32;
        (mantisse as f32) / ((1u32 << 24) as f32)
    }

    /// Produit un flottant dans `[min, max)`.
    pub fn entre_f32(&mut self, min: f32, max: f32) -> f32 {
        min + self.flottant_01() * (max - min)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meme_graine_meme_suite() {
        let mut a = Generateur::nouveau(42);
        let mut b = Generateur::nouveau(42);
        for _ in 0..100 {
            assert_eq!(a.suivant_u64(), b.suivant_u64());
        }
    }

    #[test]
    fn bornes_respectees() {
        let mut rng = Generateur::nouveau(12345);
        assert_eq!(rng.entre_usize(0), 0);
        for _ in 0..200 {
            let v = rng.entre_usize(7);
            assert!(v < 7);
            let f = rng.flottant_01();
            assert!((0.0..1.0).contains(&f));
        }
    }
}
