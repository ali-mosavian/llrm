//! `Shared`: a value its copies share until one of them is edited.

use std::sync::Arc;

/// A copy is an increment of a count; an edit copies the value first if
/// another holds it (`Arc::make_mut`). For what is copied far more often than
/// it is changed: a call's attributes, a block's lists.
#[derive(Eq, Hash, PartialEq)]
pub struct Shared<T>(Arc<T>);

impl<T> Shared<T> {
    pub fn new(value: T) -> Self {
        Self(Arc::new(value))
    }
}

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<T: Default> Default for Shared<T> {
    fn default() -> Self {
        Self(Arc::default())
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for Shared<T> {
    fn fmt(
        &self,
        out: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        self.0.fmt(out)
    }
}

impl<T> std::ops::Deref for Shared<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: Clone> std::ops::DerefMut for Shared<T> {
    fn deref_mut(&mut self) -> &mut T {
        Arc::make_mut(&mut self.0)
    }
}

impl<T> From<T> for Shared<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

impl<A, T: FromIterator<A>> FromIterator<A> for Shared<T> {
    fn from_iter<I: IntoIterator<Item = A>>(items: I) -> Self {
        Self::new(items.into_iter().collect())
    }
}

impl<'a, T> IntoIterator for &'a Shared<T>
where
    &'a T: IntoIterator,
{
    type Item = <&'a T as IntoIterator>::Item;
    type IntoIter = <&'a T as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter {
        (&*self.0).into_iter()
    }
}

impl<T: PartialEq> PartialEq<Vec<T>> for Shared<Vec<T>> {
    fn eq(
        &self,
        other: &Vec<T>,
    ) -> bool {
        *self.0 == *other
    }
}

impl<T: PartialEq, const N: usize> PartialEq<[T; N]> for Shared<Vec<T>> {
    fn eq(
        &self,
        other: &[T; N],
    ) -> bool {
        self.0.as_slice() == other.as_slice()
    }
}

impl<T: PartialEq> PartialEq<[T]> for Shared<Vec<T>> {
    fn eq(
        &self,
        other: &[T],
    ) -> bool {
        self.0.as_slice() == other
    }
}

impl<T: PartialEq> PartialEq<Shared<Vec<T>>> for Vec<T> {
    fn eq(
        &self,
        other: &Shared<Vec<T>>,
    ) -> bool {
        *self == *other.0
    }
}

#[cfg(test)]
mod tests {
    use super::Shared;

    #[test]
    fn a_copy_shares_the_value_until_one_is_edited() {
        let one: Shared<Vec<i32>> = [1, 2].into_iter().collect();
        let mut two = one.clone();
        assert!(std::ptr::eq(&*one, &*two), "a copy was an allocation of its own");
        two.push(3);
        assert_eq!(one, [1, 2]);
        assert_eq!(two, [1, 2, 3]);
    }
}
