# Concepts

* iterators are lazy, they are an object which can iterate over a collection,
  but are themselves not the collection, and building one doesn't actually 
  perform the iteration.
* consuming adaptors are methods on iterators which consume the iterator
* iterator adaptors are methods that consume one iterator and output another
* associated types allow for a generic trait that can be implented only once
  on a given struct