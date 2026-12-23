//! `Repository<T>` on IndexedDB: one object store per record type, one transaction per call.

use super::Database;
use std::marker::PhantomData;
use std::rc::Rc;

use idb::{Query, TransactionMode};
use pumpen_core::ports::{Repository, StoreError};
use pumpen_core::record::{Record, RecordId, Timestamp};
use wasm_bindgen::JsValue;

use super::database::finish;
use super::error::StorageError;
use super::json::{from_js, to_js};

/// Repository of one record type. Every `put` and `soft_delete` is its own transaction and
/// has committed when its future resolves.
pub struct IdbRepository<T> {
    db: Rc<idb::Database>,
    _record: PhantomData<T>,
}

impl<T: Record> IdbRepository<T> {
    pub(super) fn new(db: Rc<idb::Database>) -> Self {
        Self {
            db,
            _record: PhantomData,
        }
    }

    fn decode(value: &JsValue) -> Result<T, StorageError> {
        Ok(serde_json::from_value(from_js(value)?)?)
    }

    fn encode(record: &T) -> Result<JsValue, StorageError> {
        to_js(&serde_json::to_value(record)?)
    }

    async fn all(&self) -> Result<Vec<T>, StorageError> {
        let tx = self
            .db
            .transaction(&[T::STORE], TransactionMode::ReadOnly)?;
        let values = tx.object_store(T::STORE)?.get_all(None, None)?.await?;
        values.iter().map(Self::decode).collect()
    }

    async fn get_one(&self, id: &RecordId) -> Result<Option<T>, StorageError> {
        let tx = self
            .db
            .transaction(&[T::STORE], TransactionMode::ReadOnly)?;
        let value = tx
            .object_store(T::STORE)?
            .get(Query::from(JsValue::from_str(id.as_str())))?
            .await?;
        value.as_ref().map(Self::decode).transpose()
    }

    async fn put_one(&self, record: &T) -> Result<(), StorageError> {
        let value = Self::encode(record)?;
        let tx = self
            .db
            .transaction(&[T::STORE], TransactionMode::ReadWrite)?;
        tx.object_store(T::STORE)?.put(&value, None)?;
        finish(tx).await
    }

    async fn soft_delete_one(&self, id: &RecordId, now: Timestamp) -> Result<(), StoreError> {
        let tx = self
            .db
            .transaction(&[T::STORE], TransactionMode::ReadWrite)
            .map_err(StorageError::from)?;
        let store = tx.object_store(T::STORE).map_err(StorageError::from)?;
        let found = store
            .get(Query::from(JsValue::from_str(id.as_str())))
            .map_err(StorageError::from)?
            .await
            .map_err(StorageError::from)?;
        let Some(found) = found else {
            let _ = tx.abort();
            return Err(StoreError::NotFound(id.clone()));
        };
        let mut record = Self::decode(&found)?;
        record.meta_mut().soft_delete(now);
        store
            .put(&Self::encode(&record)?, None)
            .map_err(StorageError::from)?;
        Ok(finish(tx).await?)
    }

    async fn purge(&self) -> Result<usize, StorageError> {
        let tx = self
            .db
            .transaction(&[T::STORE], TransactionMode::ReadWrite)?;
        let store = tx.object_store(T::STORE)?;
        let values = store.get_all(None, None)?.await?;
        let mut doomed = Vec::new();
        for value in &values {
            let record = Self::decode(value)?;
            if record.meta().is_deleted() {
                doomed.push(record.meta().id.clone());
            }
        }
        for id in &doomed {
            store.delete(Query::from(JsValue::from_str(id.as_str())))?;
        }
        finish(tx).await?;
        Ok(doomed.len())
    }
}

impl Database {
    /// Writes two records in one transaction: both are saved or neither.
    pub async fn put_pair<A: Record, B: Record>(&self, a: &A, b: &B) -> Result<(), StorageError> {
        let (a, b) = (
            IdbRepository::<A>::encode(a)?,
            IdbRepository::<B>::encode(b)?,
        );
        let repo = self.repository::<A>();
        let tx = repo
            .db
            .transaction(&[A::STORE, B::STORE], TransactionMode::ReadWrite)?;
        tx.object_store(A::STORE)?.put(&a, None)?;
        tx.object_store(B::STORE)?.put(&b, None)?;
        finish(tx).await
    }
}

impl<T: Record> Repository<T> for IdbRepository<T> {
    async fn get(&self, id: &RecordId) -> Result<Option<T>, StoreError> {
        Ok(self.get_one(id).await?)
    }

    async fn list(&self) -> Result<Vec<T>, StoreError> {
        let mut records = self.all().await?;
        records.retain(|r| !r.meta().is_deleted());
        Ok(records)
    }

    async fn list_all(&self) -> Result<Vec<T>, StoreError> {
        Ok(self.all().await?)
    }

    async fn put(&self, record: &T) -> Result<(), StoreError> {
        Ok(self.put_one(record).await?)
    }

    async fn soft_delete(&self, id: &RecordId, now: Timestamp) -> Result<(), StoreError> {
        self.soft_delete_one(id, now).await
    }

    async fn purge_deleted(&self) -> Result<usize, StoreError> {
        Ok(self.purge().await?)
    }
}
