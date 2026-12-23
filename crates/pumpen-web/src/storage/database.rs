//! The `pumpen` database: open, upgrade, export and replace, all with a safety copy.

use std::cell::RefCell;
use std::rc::Rc;

use idb::{
    DatabaseEvent, Event, Factory, KeyPath, ObjectStoreParams, Query, Request, Transaction,
    TransactionMode, TransactionResult,
};
use pumpen_core::cleanup::Cleanup;
use pumpen_core::migration::{FORMAT_VERSION, MigrationError, StoreData, convert_to_current};
use pumpen_core::record::{Record, stores};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

use super::error::StorageError;
use super::json::{from_js, to_js};
use super::repository::IdbRepository;

const NAME: &str = "pumpen";

/// Migration function: upgrades data from the given version to the one the database targets.
type Convert = fn(u32, &mut StoreData) -> Result<(), MigrationError>;

/// Name of the safety copy made before leaving data format version `version`.
fn backup_name(version: u32) -> String {
    format!("pumpen-backup-before-v{version}")
}

#[cfg(debug_assertions)]
thread_local! {
    static FORCE_FAILURE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Debug builds only: the next write of stores (upgrade, replace) fails half way, to prove
/// that the original data stays and the safety copy remains.
#[cfg(debug_assertions)]
#[allow(dead_code)] // Called by hand from the browser console while proving the safety copy.
pub fn force_next_write_failure() {
    FORCE_FAILURE.with(|f| f.set(true));
}

fn forced_failure_point() -> Result<(), StorageError> {
    #[cfg(debug_assertions)]
    if FORCE_FAILURE.with(|f| f.replace(false)) {
        return Err(StorageError::Forced);
    }
    Ok(())
}

/// Waits until the transaction has committed.
pub(super) async fn finish(tx: Transaction) -> Result<(), StorageError> {
    match tx.await? {
        TransactionResult::Committed => Ok(()),
        TransactionResult::Aborted => Err(StorageError::Aborted),
    }
}

/// Handle to the open `pumpen` database. Cheap to clone.
#[derive(Clone)]
pub struct Database {
    inner: Rc<idb::Database>,
}

impl Database {
    /// Opens `pumpen`, creating or upgrading it to [`FORMAT_VERSION`], and silently asks the
    /// browser for persistent storage.
    pub async fn open() -> Result<Database, StorageError> {
        let db = Self::open_with(FORMAT_VERSION, convert_to_current).await?;
        request_persistence().await;
        Ok(db)
    }

    /// Like [`Database::open`] for another target version and migration chain; lets a debug
    /// build simulate an upgrade from an older format.
    pub(crate) async fn open_with(target: u32, convert: Convert) -> Result<Database, StorageError> {
        let factory = Factory::new()?;
        let mut request = factory.open(NAME, None)?;
        request.on_upgrade_needed(|event| {
            // A brand-new database: create its stores.
            if let Ok(db) = event.database() {
                create_missing_stores(&db);
            }
        });
        let mut db = request.await?;
        let found = db.version()?;
        if found == target {
            return Ok(Self::wrap(db));
        }

        // Older (or newer) data: copy it away, convert in memory, write in one transaction.
        let mut data = read_all(&db).await?;
        let backup = write_backup(&factory, found, &data).await;
        if let Err(e) = backup {
            db.close();
            return Err(e);
        }
        if let Err(e) = convert(found, &mut data) {
            db.close();
            return Err(e.into());
        }
        db.close();
        let upgraded = upgrade(&factory, target, data).await?;
        // Success: the copy is no longer needed. A failed delete only leaves the copy behind.
        if let Ok(request) = factory.delete(&backup_name(found)) {
            let _ = request.await;
        }
        db = upgraded;
        Ok(Self::wrap(db))
    }

    fn wrap(mut db: idb::Database) -> Database {
        // Let a newer app version upgrade the data: close when another tab asks.
        db.on_version_change(|event| {
            if let Some(target) = event.target() {
                let target: JsValue = target.into();
                if let Ok(close) = js_sys::Reflect::get(&target, &"close".into())
                    && let Some(close) = close.dyn_ref::<js_sys::Function>()
                {
                    let _ = close.call0(&target);
                }
            }
        });
        Database { inner: Rc::new(db) }
    }

    /// Repository of record type `T`, backed by the object store `T::STORE`.
    pub fn repository<T: Record>(&self) -> IdbRepository<T> {
        IdbRepository::new(self.inner.clone())
    }

    /// Every record of every store, soft-deleted ones included.
    pub async fn export_all(&self) -> Result<StoreData, StorageError> {
        read_all(&self.inner).await
    }

    /// Deletes the whole `pumpen` database: closes this connection first, then deletes. If
    /// another open page keeps the database open the delete is reported as
    /// [`StorageError::Blocked`] and the data is still there (the handle is closed, so the page
    /// must be reloaded). Safety copies of an interrupted upgrade are deleted too.
    pub async fn delete_all(&self) -> Result<(), StorageError> {
        self.inner.close();
        let factory = Factory::new()?;
        probe_for_blockers(&factory).await?;
        delete_database(&factory, NAME).await?;
        for version in 1..=FORMAT_VERSION {
            delete_database(&factory, &backup_name(version)).await?;
        }
        Ok(())
    }

    /// Replaces all data by `data` (already in the current format). The current data is copied
    /// to `pumpen-backup-before-v{n}` first and the copy is deleted only after the write
    /// succeeded; on failure nothing changes and the copy stays.
    pub async fn replace_all(&self, data: StoreData) -> Result<(), StorageError> {
        if let Some(unknown) = data.keys().find(|k| !stores::ALL.contains(&k.as_str())) {
            return Err(StorageError::UnknownStore(unknown.clone()));
        }
        let version = self.inner.version()?;
        let current = read_all(&self.inner).await?;
        let factory = Factory::new()?;
        write_backup(&factory, version, &current).await?;

        let tx = self
            .inner
            .transaction(stores::ALL, TransactionMode::ReadWrite)?;
        if let Err(e) = write_stores(&tx, &data) {
            let _ = tx.abort();
            return Err(e);
        }
        finish(tx).await?;
        if let Ok(request) = factory.delete(&backup_name(version)) {
            let _ = request.await;
        }
        Ok(())
    }

    /// Carries out a clean-up in one transaction: all of it happens or none. The records are
    /// removed for good, not soft-deleted.
    pub async fn apply_cleanup(&self, cleanup: &Cleanup) -> Result<(), StorageError> {
        let tx = self
            .inner
            .transaction(stores::ALL, TransactionMode::ReadWrite)?;
        if let Err(e) = write_cleanup(&tx, cleanup) {
            // Without this the transaction would commit what was already requested.
            let _ = tx.abort();
            return Err(e);
        }
        finish(tx).await
    }
}

/// A delete that is blocked stays queued and runs as soon as the other page closes, which would
/// wipe data after an error was shown. So first ask with a harmless request: opening `pumpen`
/// one version higher reaches the same open connections, but its upgrade aborts at once, so
/// when it is queued and runs later it changes nothing. Blocked: `Err(Blocked)`.
async fn probe_for_blockers(factory: &Factory) -> Result<(), StorageError> {
    let current = {
        let db = factory.open(NAME, None)?.await?;
        let version = db.version()?;
        db.close();
        version
    };
    let mut request = factory.open(NAME, Some(current + 1))?;
    request.on_upgrade_needed(|event| {
        if let Ok(target) = event.target()
            && let Some(tx) = target.transaction()
        {
            let _ = tx.abort();
        }
    });
    let blocked = Rc::new(std::cell::Cell::new(false));
    let flag = blocked.clone();
    let blocked_promise = js_sys::Promise::new(&mut |resolve, _| {
        let flag = flag.clone();
        request.on_blocked(move |_| {
            flag.set(true);
            let _ = resolve.call0(&JsValue::NULL);
        });
    });
    let done = wasm_bindgen_futures::future_to_promise(async move {
        // The aborted upgrade ends in an error; that is the expected outcome.
        if let Ok(db) = request.await {
            db.close();
        }
        Ok(JsValue::NULL)
    });
    let race = js_sys::Promise::race(&js_sys::Array::of2(&done, &blocked_promise));
    JsFuture::from(race)
        .await
        .map_err(|_| StorageError::Idb("probe failed".into()))?;
    if blocked.get() {
        return Err(StorageError::Blocked);
    }
    Ok(())
}

/// Deletes the database `name`. Resolves to `Blocked` as soon as the browser reports that open
/// connections hold the delete back.
async fn delete_database(factory: &Factory, name: &str) -> Result<(), StorageError> {
    let mut request = factory.delete(name)?;
    let blocked = Rc::new(std::cell::Cell::new(false));
    let flag = blocked.clone();
    let blocked_promise = js_sys::Promise::new(&mut |resolve, _| {
        let flag = flag.clone();
        request.on_blocked(move |_| {
            flag.set(true);
            let _ = resolve.call0(&JsValue::NULL);
        });
    });
    let done = wasm_bindgen_futures::future_to_promise(async move {
        request
            .await
            .map(|_| JsValue::NULL)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    });
    let race = js_sys::Promise::race(&js_sys::Array::of2(&done, &blocked_promise));
    JsFuture::from(race)
        .await
        .map_err(|e| StorageError::Idb(e.as_string().unwrap_or_else(|| "delete failed".into())))?;
    if blocked.get() {
        return Err(StorageError::Blocked);
    }
    Ok(())
}

/// Creates every store of [`stores::ALL`] that is missing; key path `id`.
fn create_missing_stores(db: &idb::Database) {
    let existing = db.store_names();
    for name in stores::ALL {
        if !existing.iter().any(|e| e == name) {
            let mut params = ObjectStoreParams::new();
            params.key_path(Some(KeyPath::new_single("id")));
            let _ = db.create_object_store(name, params);
        }
    }
}

/// All records of all stores that exist in `db`.
async fn read_all(db: &idb::Database) -> Result<StoreData, StorageError> {
    let present = db.store_names();
    let names: Vec<&str> = stores::ALL
        .iter()
        .copied()
        .filter(|n| present.iter().any(|p| p == n))
        .collect();
    let mut data = StoreData::new();
    if names.is_empty() {
        return Ok(data);
    }
    let tx = db.transaction(&names, TransactionMode::ReadOnly)?;
    let mut requests = Vec::new();
    for name in &names {
        requests.push((*name, tx.object_store(name)?.get_all(None, None)?));
    }
    for (name, request) in requests {
        let values = request.await?;
        let records = values.iter().map(from_js).collect::<Result<_, _>>()?;
        data.insert(name.to_string(), records);
    }
    Ok(data)
}

/// Clears every store and writes `data` into it. Must run inside one transaction; the caller
/// aborts it on error. Stores missing from `data` end up empty.
fn write_stores(tx: &Transaction, data: &StoreData) -> Result<(), StorageError> {
    for name in stores::ALL {
        let store = tx.object_store(name)?;
        store.clear()?;
        for record in data.get(*name).into_iter().flatten() {
            store.put(&to_js(record)?, None)?;
        }
        forced_failure_point()?;
    }
    Ok(())
}

/// The requests of [`Database::apply_cleanup`]. Must run inside one transaction; the caller
/// aborts it on error.
fn write_cleanup(tx: &Transaction, cleanup: &Cleanup) -> Result<(), StorageError> {
    for (name, record) in &cleanup.change {
        tx.object_store(name)?.put(&to_js(record)?, None)?;
    }
    for (name, id) in &cleanup.delete {
        tx.object_store(name)?
            .delete(Query::from(JsValue::from_str(id.as_str())))?;
    }
    for name in &cleanup.clear {
        tx.object_store(name)?.clear()?;
        forced_failure_point()?;
    }
    Ok(())
}

/// Writes the safety copy: a fresh database with the stores and records of `data`.
async fn write_backup(
    factory: &Factory,
    version: u32,
    data: &StoreData,
) -> Result<(), StorageError> {
    let name = backup_name(version);
    factory.delete(&name)?.await?;
    let failure = Rc::new(RefCell::new(None));
    let mut request = factory.open(&name, Some(1))?;
    let slot = failure.clone();
    let data = data.clone();
    request.on_upgrade_needed(move |event| {
        let result = (|| -> Result<(), StorageError> {
            create_missing_stores(&event.database()?);
            let tx = event.target()?.transaction().ok_or(StorageError::Aborted)?;
            let result = write_plain(&tx, &data);
            if result.is_err() {
                let _ = tx.abort();
            }
            result
        })();
        if let Err(e) = result {
            *slot.borrow_mut() = Some(e);
        }
    });
    let outcome = request.await;
    let failed = failure.borrow_mut().take();
    if let Some(e) = failed {
        // The copy is incomplete: do not leave it looking like a good one.
        if let Ok(request) = factory.delete(&name) {
            let _ = request.await;
        }
        return Err(e);
    }
    outcome?.close();
    Ok(())
}

/// Writes `data` without clearing and without the forced failure (fresh copy database).
fn write_plain(tx: &Transaction, data: &StoreData) -> Result<(), StorageError> {
    for (name, records) in data {
        let store = tx.object_store(name)?;
        for record in records {
            store.put(&to_js(record)?, None)?;
        }
    }
    Ok(())
}

/// Opens `pumpen` at `target`; inside the upgrade transaction the stores are created if needed
/// and replaced by `data`. If anything fails the transaction aborts and the old version and
/// data stay as they were.
async fn upgrade(
    factory: &Factory,
    target: u32,
    data: StoreData,
) -> Result<idb::Database, StorageError> {
    let failure = Rc::new(RefCell::new(None));
    let slot = failure.clone();
    let mut request = factory.open(NAME, Some(target))?;
    request.on_upgrade_needed(move |event| {
        let result = (|| -> Result<(), StorageError> {
            create_missing_stores(&event.database()?);
            let tx = event.target()?.transaction().ok_or(StorageError::Aborted)?;
            let result = write_stores(&tx, &data);
            if result.is_err() {
                let _ = tx.abort();
            }
            result
        })();
        if let Err(e) = result {
            *slot.borrow_mut() = Some(e);
        }
    });
    // Another open page (an old tab or window) can keep the old version open and so hold the
    // upgrade back. Report that at once instead of loading forever; the queued upgrade still
    // runs when the other page closes.
    let blocked = Rc::new(std::cell::Cell::new(false));
    let flag = blocked.clone();
    let blocked_promise = js_sys::Promise::new(&mut |resolve, _| {
        let flag = flag.clone();
        request.on_blocked(move |_| {
            flag.set(true);
            let _ = resolve.call0(&JsValue::NULL);
        });
    });
    let opened = Rc::new(RefCell::new(None));
    let slot_db = opened.clone();
    let done = wasm_bindgen_futures::future_to_promise(async move {
        match request.await {
            Ok(db) => {
                *slot_db.borrow_mut() = Some(db);
                Ok(JsValue::NULL)
            }
            Err(e) => Err(JsValue::from_str(&e.to_string())),
        }
    });
    let race = js_sys::Promise::race(&js_sys::Array::of2(&done, &blocked_promise));
    let result = JsFuture::from(race).await;
    if blocked.get() {
        return Err(StorageError::Blocked);
    }
    if let Some(e) = failure.borrow_mut().take() {
        return Err(e);
    }
    result
        .map_err(|e| StorageError::Idb(e.as_string().unwrap_or_else(|| "upgrade failed".into())))?;
    opened.borrow_mut().take().ok_or(StorageError::Aborted)
}

/// Asks the browser to keep the data (`navigator.storage.persist()`), silently: the answer is
/// not shown anywhere and failures are ignored.
async fn request_persistence() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let storage = window.navigator().storage();
    if let Ok(persisted) = storage.persisted()
        && let Ok(value) = JsFuture::from(persisted).await
        && value.as_bool() == Some(true)
    {
        return;
    }
    if let Ok(persist) = storage.persist() {
        let _ = JsFuture::from(persist).await;
    }
}
