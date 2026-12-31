//! Eight values held as two four-value baseline registers side by side.
use super::{
    Four,
    Lanes,
};

/// [`Lanes`] as two registers of four.
#[allow(dead_code)] // on a target without them
#[derive(Clone, Copy)]
pub struct Two<F>(F, F);

#[allow(clippy::inline_always)] // compiled for its caller's lanes
impl<F: Four> Lanes for Two<F> {
    #[inline(always)]
    fn load(from: &[f32; 8]) -> Self {
        let [a, b, c, d, e, f, g, h] = *from;
        return Self(F::load(&[a, b, c, d]), F::load(&[e, f, g, h]));
    }
    #[inline(always)]
    fn store(
        self,
        to: &mut [f32; 8],
    ) {
        let (mut low, mut high) = ([0.0; 4], [0.0; 4]);
        self.0.store(&mut low);
        self.1.store(&mut high);
        to[..4].copy_from_slice(&low);
        to[4..].copy_from_slice(&high);
    }
    #[inline(always)]
    #[cfg(test)]
    fn all(x: f32) -> Self {
        return Self(F::all(x), F::all(x));
    }
    #[inline(always)]
    fn add(
        self,
        o: Self,
    ) -> Self {
        return Self(self.0.add(o.0), self.1.add(o.1));
    }
    #[inline(always)]
    fn sub(
        self,
        o: Self,
    ) -> Self {
        return Self(self.0.sub(o.0), self.1.sub(o.1));
    }
    #[inline(always)]
    fn mul(
        self,
        o: Self,
    ) -> Self {
        return Self(self.0.mul(o.0), self.1.mul(o.1));
    }
    #[inline(always)]
    #[cfg(test)]
    fn max(
        self,
        o: Self,
    ) -> Self {
        return Self(self.0.max(o.0), self.1.max(o.1));
    }
    #[inline(always)]
    fn reversed(self) -> Self {
        return Self(self.1.reversed(), self.0.reversed());
    }
    #[inline(always)]
    #[cfg(test)]
    fn transpose(x: [Self; 8]) -> [Self; 8] {
        let [a, b, c, d] = F::transpose([x[0].0, x[1].0, x[2].0, x[3].0]);
        let [e, f, g, h] = F::transpose([x[0].1, x[1].1, x[2].1, x[3].1]);
        let [i, j, k, l] = F::transpose([x[4].0, x[5].0, x[6].0, x[7].0]);
        let [m, n, o, p] = F::transpose([x[4].1, x[5].1, x[6].1, x[7].1]);
        return [
            Self(a, i),
            Self(b, j),
            Self(c, k),
            Self(d, l),
            Self(e, m),
            Self(f, n),
            Self(g, o),
            Self(h, p),
        ];
    }
}
