use std::boxed::Box;
use std::fmt::Debug;

// a single member structure looks pointless, could have a bunch of functions
// that operate on "a head node" by having a `head: Link<T>` parameter. But this
// in this case we explicitely track which is "the" head node between calls
// to different methods, and it conveniently groups the functions into a name
#[derive(Debug)]
pub struct List<T: Debug> {
    head: Link<T>
}

// aliasing, notice the ;
type Link<T> = Option<Box<Node<T>>>;

#[derive(Debug)]
struct Node<T> {
    value: T,
    next: Link<T>,
}

// we're implementing functionality for any T (that is Debug so we can print
// if we want to), and then the List will of course have the type T
impl<T: Debug> List<T> {
    // equivalent of a constructor, note capitalized Self is the type
    pub fn new() -> Self {
        List { head: None }
    }

    // pushing onto the list will add a node pointing to the last head, and
    // make that the head
    // note: this is a method as it uses self, and it needs to be the only
    // borrow of self so it can modify whatever it owns (the head)
    pub fn push(&mut self, value: T) {
        // error: not possible to move head out of self, moving something
        // owned by somethign else requires moving the parent enitrely
        // (otherwise the parent would be left in an invalid state)
        // let new_node = Node { value, next: self.head };
        
        // this swaps head for the None value
        let new_node = Box::new(Node { value, next: self.head.take() });
        // equivalent to:
        // let new_node = None { value, mem::replace(&mut self.head, None) };

        // and now set the head to the latest node which correctly starts the
        // link chain
        self.head = Some(new_node);
    }

    // pop the head of the list, and return its value, if the list is empty
    // reutrns None
    pub fn pop(&mut self) -> Option<T> {
        // head is currently owed by self, so to replace it we need to once
        // again replace it with take

        // consider:
        // match self.head { Some(_) => { self.head.take().unwrap() ... 
        // this is clearly suboptimal as we know from the branch that there
        // is `Some` in the head, but we're then writing code that still handles
        // the `None` case

        // consider then:
        // match self.head.take() { Some(node) => ...
        // this works, take will move node into the branch, and we'll return
        // the value out of it and move its next into the head

        // but the match option { None => None, Some(x) => Some(y) } pattern
        // has a method dedicated to it

        self.head.take().map(|node| {
            self.head = node.next;
            // error: this should fail since next has been moved, and it does,
            // since println will try to borrow node, but node the current
            // scope has moved the value when assigning next to head
            // println!("{:?}", node);
            node.value
        })
    }

    // peek by looking at the the head value
    // note: it would be possible to return T if T is Copy, but in this case
    // we don't know that, and we can't take ownership of T from its Node
    pub fn peek(&self) -> Option<&T> {
        // error: the map closure will take the contents of the option by value
        // no amount of ref anf & can fix this
        // self.head.map(|node| node.value);

        // a match here with a ref in the pattern will work to get a reference
        // to the option value
        // match self.head {
        //     None => None,
        //     Some(ref node) => Some(&node.value),
        // }

        // but match option { Some(ref node) ... as a method to avoid this
        // note: here the `node` is a reference, but the `.` operator will
        // dereference as needed to do what is requested (here getting value)
        self.head.as_ref().map(|node| &node.value)
    }

    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.head.as_mut().map(|node| &mut node.value)
    }
}

// we're implementing the Drop trait for our List to avoid the compiler running
// into a possibly nasty recursion when dropping automatically
impl<T: Debug> Drop for List<T> {
    fn drop(&mut self) {
        // need to iterate through the list and replace the nodes with None
        // so that when the Box is dropped, it doesn't need to recurse into
        // the nested nodes before clearing the pointers
        let mut current_head = self.head.take();
        while let Some(mut node) = current_head {
            current_head = node.next.take();
        }
    }
}

// there are 3 "signatures" for iterating a collection
// 1. move the collection into the iterator, consuming it
// 2. yield references to the elements of the collection, making a borrow
// 3. yield mutable references to the elements
// the first one is exactly the behaviour of pop, but the other two will
// require storing state about where we are in the iteration.
// generally an "iterator" struct is made to hold the state of the iteration

// the state of the into iter is just the list itself since its head
// will keep pointing to the next element
// note: tuple struct syntax, it's just a named tuple of a single element: List
pub struct IntoIter<T: Debug>(List<T>);

// the state of the iter (references) is the next node to visit
pub struct Iter<'a, T: Debug> {
    // note: we could've re-used `Link`, but they are semantically different
    // and more importantly, the role of Box in link is to have a sized type
    // for the collection, which is not a concern here. We'll also not be
    // directly yielding `Link`s as those are owned by `List`, we want to warp
    // the current node in an `Option` to implement the `None` end of iteration.
    next: Option<&'a Node<T>>,
}

// the state of the iter (references) is the next node to visit
pub struct IterMut<'a, T: Debug> {
    // same as above but clearly the node must be mutable if its owned value
    // will be mutated
    next: Option<&'a mut Node<T>>,
}

// there are idiomatic method names used to build the iterator state
impl<T: Debug> List<T> {
    // note: this signature actually moves self into the method, meaning the
    // object will be consuemd by the call
    pub fn into_iter(self) -> IntoIter<T> {
        // just pass the list into the tuple
        IntoIter(self)
    }

    pub fn iter(&self) -> Iter<T> {
        // need to get a reference to the head node or None, which is `map`

        // error: this is trying to move the actual Option<Box>, but clearly
        // this would leave the List broken as head would no longer exist,
        // and also Iter wants a node, not a box
        // Iter { next: self.head.map(|node| node) }

        // error: as_ref() will borrow head to make a new Option whose value
        // is a reference to the original, so now we can definitely consume
        // this new Option in map, but now the value's type is even more wrong,
        // its a reference to an option of a box of the value we want
        // Iter { next: self.head.as_ref().map(|node| node) }

        // make a new option refering to the orignal one's value, then deref
        // it to get the original box, and deref that to get its value, then
        // take a reference to that since we're not moving the node
        Iter { next: self.head.as_ref().map(|node| &**node) }
    }

    pub fn iter_mut(&mut self) -> IterMut<T> {
        IterMut { next: self.head.as_mut().map(|node| &mut **node) }
    }
}

// the Iterator trait will allow List to use all of rust's default iterator
// implementations
impl<T: Debug> Iterator for IntoIter<T> {
    type Item = T;

    // the mutable version of next consumes the iterator, which is what `pop`
    // does so its a straighforward adaptation
    // note: here would say the output type is T, since Self::Item is an 
    // alias of T, but that would make refactoring harder
    fn next(&mut self) -> Option<Self::Item> {
        // remember this is impleted on the `IntoIter` struct which holds
        // a list at tuple index 0
        self.0.pop()
    }
}

// read: we're implementing the Iterator trait for Iter structs with lifetime 'a
// and a type that is Debug. So this code won't apply to any Iter that doesn't
// have lifetime 'a, which is totally generic but the compiler will actually
// match 'a against other lifetime and say this signature doesn't apply to
// any Iter that can outlive the borrowed items (i.e. the life time of List).
impl<'a, T: Debug> Iterator for Iter<'a, T> {
    // note: the item type is a reference, it doesn't have to be, but that's
    // the convention for Iter, to return references to the collection's
    // underlying data
    type Item = &'a T;

    // note: didn't need to propagate lifetimes becuase of elision, the 
    // compiler assumes the output lifetime is the same (or longer) as the Iter
    // lifetime, and since this is right it will compile
    fn next(&mut self) -> Option<Self::Item> {
        // need to 1. get the next node, 2. assign its next node to the iter,
        // 3. return the node's value
        match self.next {
            None => None,
            // note: here the reference to node is moved into the match arm,
            // but references are Copy, so the reference is actually duplicated
            // it stays in self.next, and is copied into the match arm.
            Some(node) => {
                // and we overwrite next
                self.next = node.next.as_ref().map(|node| &**node);
                Some(&node.value)
            }
        }
    }
}

impl<'a, T: Debug> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<Self::Item> {
        // this time we need to take owernship of the node reference since
        // mutable references are not Copy: they are exclusive, there can be
        // only 1 mutable reference at a time
        match self.next.take() {
            None => None,
            Some(node) => {
                self.next = node.next.as_mut().map(|node| &mut **node);
                Some(&mut node.value)
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn list_123() -> List<i32> {
        let mut list = List::new();
        list.push(1);
        list.push(2);
        list.push(3);
        list
    }

    #[test]
    fn test_push_pop() {
        let mut list = list_123();
        assert_eq!(list.pop(), Some(3));
        assert_eq!(list.pop(), Some(2));
        assert_eq!(list.pop(), Some(1));
        assert_eq!(list.pop(), None);
    }

    #[test]
    fn test_peek() {
        let list = list_123();
        assert_eq!(list.peek(), Some(&3));
    }

    #[test]
    fn test_peek_empty() {
        let list = List::<i32>::new();
        assert_eq!(list.peek(), None);
    }

    #[test]
    fn test_peek_mut() {
        let mut list = list_123();
        // note: the option is not mutable, but it has a mutable borrow to 
        // some data it doesn't own. Since it doesn't own the data its 
        // mutability doesn't affect the data. In other words a mutable borrow
        // is always a mutable borrow regardless of the mutability of a
        // containing object.
        let last_value = list.peek_mut();
        assert_eq!(last_value, Some(&mut 3));

        // this works fine:
        // if let Some(value) = last_value {
        //     *value += 1;
        // }

        // but again we are mapping some function onto the value if it is Some
        last_value.map(|value| { *value += 1; });

        // error: `last_value` was moved into `map`, which is required since
        // map moves the `Option` value into the closure, but again this 
        // has no bearing on the underlying node value as it is not owned by
        // `last_value`
        // println!("{:?}", last_value);

        assert_eq!(list.peek(), Some(&4));
    }

    #[test]
    fn test_into_iter() {
        let mut into_iter = list_123().into_iter();
        assert_eq!(into_iter.next(), Some(3));
        assert_eq!(into_iter.next(), Some(2));
        assert_eq!(into_iter.next(), Some(1));
        assert_eq!(into_iter.next(), None);

        let into_iter = list_123().into_iter();
        let mut results = Vec::new();
        for element in into_iter {
            results.push(element);
        }
        assert_eq!(results, vec![3, 2, 1]);
    }

    #[test]
    fn test_iter() {
        let list = list_123();
        let mut iter = list.iter();
        assert_eq!(iter.next(), Some(&3));
        assert_eq!(iter.next(), Some(&2));
        assert_eq!(iter.next(), Some(&1));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn test_iter_mut() {
        let mut list = list_123();

        let mut iter_mut = list.iter_mut();
        assert_eq!(iter_mut.next(), Some(&mut 3));
        assert_eq!(iter_mut.next(), Some(&mut 2));
        assert_eq!(iter_mut.next(), Some(&mut 1));
        assert_eq!(iter_mut.next(), None);

        let mut iter_mut = list.iter_mut();
        iter_mut.next().map(|value| { *value += 10; });
        assert_eq!(list.peek(), Some(&13));
    }
}
