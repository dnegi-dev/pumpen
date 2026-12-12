//! In-memory repository. Owned by task #19.

use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::ports::{Repository, StoreError};
use crate::record::{Record, RecordId, Timestamp};

/// Repository that keeps records in memory; every call completes at once.
#[derive(Debug)]
pub struct InMemoryRepository<T> {
    items: RefCell<BTreeMap<RecordId, T>>,
}

impl<T> Default for InMemoryRepository<T> {
    fn default() -> Self {
        Self {
            items: RefCell::new(BTreeMap::new()),
        }
    }
}

impl<T> InMemoryRepository<T> {
    pub fn new() -> Self {
        Self::default()
    }
}

impl<T: Record> Repository<T> for InMemoryRepository<T> {
    async fn get(&self, id: &RecordId) -> Result<Option<T>, StoreError> {
        Ok(self.items.borrow().get(id).cloned())
    }

    async fn list(&self) -> Result<Vec<T>, StoreError> {
        Ok(self
            .items
            .borrow()
            .values()
            .filter(|r| !r.meta().is_deleted())
            .cloned()
            .collect())
    }

    async fn list_all(&self) -> Result<Vec<T>, StoreError> {
        Ok(self.items.borrow().values().cloned().collect())
    }

    async fn put(&self, record: &T) -> Result<(), StoreError> {
        self.items
            .borrow_mut()
            .insert(record.meta().id.clone(), record.clone());
        Ok(())
    }

    async fn soft_delete(&self, id: &RecordId, now: Timestamp) -> Result<(), StoreError> {
        match self.items.borrow_mut().get_mut(id) {
            Some(r) => {
                r.meta_mut().soft_delete(now);
                Ok(())
            }
            None => Err(StoreError::NotFound(id.clone())),
        }
    }

    async fn purge_deleted(&self) -> Result<usize, StoreError> {
        let mut items = self.items.borrow_mut();
        let before = items.len();
        items.retain(|_, r| !r.meta().is_deleted());
        Ok(before - items.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{RecordMeta, stores};
    use crate::testing::block_on;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct Thing {
        #[serde(flatten)]
        meta: RecordMeta,
    }

    impl Record for Thing {
        const STORE: &'static str = stores::GYMS;
        fn meta(&self) -> &RecordMeta {
            &self.meta
        }
        fn meta_mut(&mut self) -> &mut RecordMeta {
            &mut self.meta
        }
    }

    fn thing(id: &str) -> Thing {
        Thing {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
        }
    }

    #[test]
    fn list_leaves_out_soft_deleted() {
        block_on(async {
            let repo = InMemoryRepository::new();
            repo.put(&thing("a")).await.unwrap();
            repo.put(&thing("b")).await.unwrap();
            repo.soft_delete(&RecordId::new("b"), Timestamp(7))
                .await
                .unwrap();
            let live = repo.list().await.unwrap();
            assert_eq!(live.len(), 1);
            assert_eq!(live[0].meta.id, RecordId::new("a"));
            assert_eq!(repo.list_all().await.unwrap().len(), 2);
            let b = repo.get(&RecordId::new("b")).await.unwrap().unwrap();
            assert_eq!(b.meta.deleted_at, Some(Timestamp(7)));
        });
    }

    #[test]
    fn purge_removes_only_deleted() {
        block_on(async {
            let repo = InMemoryRepository::new();
            repo.put(&thing("a")).await.unwrap();
            repo.put(&thing("b")).await.unwrap();
            repo.soft_delete(&RecordId::new("b"), Timestamp(7))
                .await
                .unwrap();
            assert_eq!(repo.purge_deleted().await.unwrap(), 1);
            let all = repo.list_all().await.unwrap();
            assert_eq!(all.len(), 1);
            assert_eq!(all[0].meta.id, RecordId::new("a"));
            assert_eq!(repo.get(&RecordId::new("b")).await.unwrap(), None);
        });
    }

    #[test]
    fn put_replaces_and_missing_delete_errors() {
        block_on(async {
            let repo = InMemoryRepository::new();
            let mut a = thing("a");
            repo.put(&a).await.unwrap();
            a.meta.touch(Timestamp(5));
            repo.put(&a).await.unwrap();
            assert_eq!(repo.list_all().await.unwrap(), vec![a]);
            let err = repo
                .soft_delete(&RecordId::new("zz"), Timestamp(1))
                .await
                .unwrap_err();
            assert_eq!(err, StoreError::NotFound(RecordId::new("zz")));
        });
    }
}
