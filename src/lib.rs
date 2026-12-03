// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-volume-manager: volume manager component model.
//!
//! Volume management with types (physical, logical, encrypted, etc.),
//! mount/unmount operations, state tracking, and JSON persistence.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum VolumeType {
    Physical,
    Logical,
    Encrypted,
    Network,
    Loop,
    Snapshot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum VolumeState {
    Unmounted,
    Mounted,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Volume {
    pub id: String,
    pub name: String,
    pub kind: VolumeType,
    pub state: VolumeState,
    pub device: String,
    pub mount_point: Option<PathBuf>,
    pub fs_type: Option<String>,
    pub size_bytes: u64,
    pub used_bytes: u64,
}

impl Volume {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        kind: VolumeType,
        device: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind,
            state: VolumeState::Unmounted,
            device: device.into(),
            mount_point: None,
            fs_type: None,
            size_bytes: 0,
            used_bytes: 0,
        }
    }

    pub fn is_mounted(&self) -> bool {
        self.state == VolumeState::Mounted
    }

    pub fn usage_percent(&self) -> f64 {
        if self.size_bytes == 0 {
            0.0
        } else {
            (self.used_bytes as f64 / self.size_bytes as f64) * 100.0
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VolumeManagerError {
    EmptyVolumeName,
    EmptyDevice,
    DuplicateVolume(String),
    VolumeNotFound(String),
    AlreadyMounted(String),
    NotMounted(String),
    InvalidMountPoint(String),
}

impl fmt::Display for VolumeManagerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyVolumeName => write!(f, "volume name must not be empty"),
            Self::EmptyDevice => write!(f, "device path must not be empty"),
            Self::DuplicateVolume(id) => write!(f, "duplicate volume {id}"),
            Self::VolumeNotFound(id) => write!(f, "volume not found {id}"),
            Self::AlreadyMounted(id) => write!(f, "volume already mounted {id}"),
            Self::NotMounted(id) => write!(f, "volume not mounted {id}"),
            Self::InvalidMountPoint(p) => write!(f, "invalid mount point {p:?}"),
        }
    }
}

impl std::error::Error for VolumeManagerError {}

pub struct VolumeManager {
    volumes: BTreeMap<String, Volume>,
}

impl VolumeManager {
    pub fn new() -> Self {
        Self {
            volumes: BTreeMap::new(),
        }
    }

    pub fn add_volume(&mut self, volume: Volume) -> Result<(), VolumeManagerError> {
        if volume.name.trim().is_empty() {
            return Err(VolumeManagerError::EmptyVolumeName);
        }
        if volume.device.trim().is_empty() {
            return Err(VolumeManagerError::EmptyDevice);
        }
        let id = volume.id.clone();
        if self.volumes.contains_key(&id) {
            return Err(VolumeManagerError::DuplicateVolume(id.clone()));
        }
        self.volumes.insert(id, volume);
        Ok(())
    }

    pub fn remove_volume(&mut self, id: &str) -> Result<(), VolumeManagerError> {
        if !self.volumes.contains_key(id) {
            return Err(VolumeManagerError::VolumeNotFound(id.into()));
        }
        self.volumes.remove(id);
        Ok(())
    }

    pub fn get_volume(&self, id: &str) -> Option<&Volume> {
        self.volumes.get(id)
    }

    pub fn get_volume_mut(&mut self, id: &str) -> Option<&mut Volume> {
        self.volumes.get_mut(id)
    }

    pub fn list_volumes(&self) -> impl Iterator<Item = &Volume> {
        self.volumes.values()
    }

    pub fn volume_count(&self) -> usize {
        self.volumes.len()
    }

    pub fn mount(&mut self, id: &str, mount_point: PathBuf) -> Result<(), VolumeManagerError> {
        let vol = self
            .volumes
            .get_mut(id)
            .ok_or_else(|| VolumeManagerError::VolumeNotFound(id.into()))?;
        if vol.is_mounted() {
            return Err(VolumeManagerError::AlreadyMounted(id.into()));
        }
        vol.state = VolumeState::Mounted;
        vol.mount_point = Some(mount_point);
        Ok(())
    }

    pub fn unmount(&mut self, id: &str) -> Result<(), VolumeManagerError> {
        let vol = self
            .volumes
            .get_mut(id)
            .ok_or_else(|| VolumeManagerError::VolumeNotFound(id.into()))?;
        if !vol.is_mounted() {
            return Err(VolumeManagerError::NotMounted(id.into()));
        }
        vol.state = VolumeState::Unmounted;
        vol.mount_point = None;
        Ok(())
    }

    pub fn set_size(&mut self, id: &str, size_bytes: u64) -> Result<(), VolumeManagerError> {
        let vol = self
            .volumes
            .get_mut(id)
            .ok_or_else(|| VolumeManagerError::VolumeNotFound(id.into()))?;
        vol.size_bytes = size_bytes;
        Ok(())
    }

    pub fn set_used(&mut self, id: &str, used_bytes: u64) -> Result<(), VolumeManagerError> {
        let vol = self
            .volumes
            .get_mut(id)
            .ok_or_else(|| VolumeManagerError::VolumeNotFound(id.into()))?;
        vol.used_bytes = used_bytes;
        Ok(())
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_VOLUME_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/volume-manager.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        let j = serde_json::to_string_pretty(&self.volumes).map_err(|e| e.to_string())?;
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        // Atomic write via sibling temp file + rename; owner-only mode —
        // volume layout must not be world-writable state.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, j).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let volumes: BTreeMap<String, Volume> =
            serde_json::from_str(&txt).map_err(|e| e.to_string())?;
        Ok(Self { volumes })
    }
}

impl Default for VolumeManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create() {
        let m = VolumeManager::new();
        assert_eq!(m.volume_count(), 0);
    }

    #[test]
    fn test_add_volume() {
        let mut m = VolumeManager::new();
        let v = Volume::new("v1", "root", VolumeType::Physical, "/dev/sda1");
        m.add_volume(v).unwrap();
        assert_eq!(m.volume_count(), 1);
        assert!(m.get_volume("v1").is_some());
    }

    #[test]
    fn test_empty_name_rejected() {
        let mut m = VolumeManager::new();
        let v = Volume::new("v1", "", VolumeType::Physical, "/dev/sda1");
        assert!(m.add_volume(v).is_err());
    }

    #[test]
    fn test_empty_device_rejected() {
        let mut m = VolumeManager::new();
        let v = Volume::new("v1", "root", VolumeType::Physical, "");
        assert!(m.add_volume(v).is_err());
    }

    #[test]
    fn test_duplicate_rejected() {
        let mut m = VolumeManager::new();
        let v = Volume::new("v1", "root", VolumeType::Physical, "/dev/sda1");
        m.add_volume(v.clone()).unwrap();
        assert!(m.add_volume(v).is_err());
    }

    #[test]
    fn test_mount_unmount() {
        let mut m = VolumeManager::new();
        let v = Volume::new("v1", "root", VolumeType::Physical, "/dev/sda1");
        m.add_volume(v).unwrap();
        m.mount("v1", PathBuf::from("/mnt/root")).unwrap();
        assert!(m.get_volume("v1").unwrap().is_mounted());
        m.unmount("v1").unwrap();
        assert!(!m.get_volume("v1").unwrap().is_mounted());
    }

    #[test]
    fn test_usage_percent() {
        let mut v = Volume::new("v1", "root", VolumeType::Physical, "/dev/sda1");
        v.size_bytes = 1000;
        v.used_bytes = 500;
        assert_eq!(v.usage_percent(), 50.0);
    }

    #[test]
    fn test_persistence() {
        let mut m = VolumeManager::new();
        let v = Volume::new("v1", "root", VolumeType::Physical, "/dev/sda1");
        m.add_volume(v).unwrap();
        let path = PathBuf::from("/tmp/test-volume.json");
        m.save_to(&path).unwrap();
        let m2 = VolumeManager::load_from(&path).unwrap();
        assert_eq!(m2.volume_count(), 1);
        std::fs::remove_file(path).ok();
    }
}

// Additional engine modules
pub mod sigmalvm;
