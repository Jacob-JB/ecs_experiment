use slotmap::{SlotMap, new_key_type};
use thiserror::Error;

#[derive(Default)]
pub struct ResourceStorage {
    resources: SlotMap<ResourceId, Option<Resource>>,
}

new_key_type! {
    pub struct ResourceId;
}

pub struct Resource {
    resource_id: ResourceId,
}

impl ResourceStorage {
    /// Assigns a new [`ResourceId`] and inserts it into storage.
    pub fn create_resource(&mut self, resource: ()) -> ResourceId {
        self.resources.insert_with_key(|resource_id| {
            let _ = resource;

            Some(Resource { resource_id })
        })
    }

    /// Removes a [`Resource`] from storage with a valid [`ResourceId`].
    ///
    /// The resource id will no longer be valid.
    /// Will return `Some(Resource)` if it was in storage.
    pub fn remove_resource(
        &mut self,
        resource_id: ResourceId,
    ) -> Result<Option<Resource>, ResourceError> {
        self.resources
            .remove(resource_id)
            .ok_or(ResourceError::InvalidResourceId)
    }

    /// Checks if a valid [`ResourceId`] is currently in storage.
    ///
    /// `true` if the resource is in storage and available to be taken.
    /// `false` if the resource has been taken and not returned yet.
    pub fn resource_availabe(&self, resource_id: ResourceId) -> Result<bool, ResourceError> {
        let resource = self
            .resources
            .get(resource_id)
            .ok_or(ResourceError::InvalidResourceId)?;

        Ok(resource.is_some())
    }

    /// Takes a [`Resource`] out of storage with a valid [`ResourceId`].
    ///
    /// Returns `Some(Resource)` if the resource is in storage.
    /// Returns `None` if the resource has been taken already and not returned yet.
    pub fn take_resource(
        &mut self,
        resource_id: ResourceId,
    ) -> Result<Option<Resource>, ResourceError> {
        let resource = self
            .resources
            .get_mut(resource_id)
            .ok_or(ResourceError::InvalidResourceId)?;

        Ok(resource.take())
    }

    /// Returns a [`Resource`] to storage with a valid [`ResourceId`].
    pub fn return_resource(&mut self, resource: Resource) -> Result<(), ResourceError> {
        let resource_entry = self
            .resources
            .get_mut(resource.resource_id)
            .ok_or(ResourceError::InvalidResourceId)?;

        let None = resource_entry else {
            return Err(ResourceError::ResourceAlreadyReturned);
        };

        *resource_entry = Some(resource);

        Ok(())
    }
}

#[derive(Error, Debug)]
pub enum ResourceError {
    #[error("The requested resource id is invalid or has since been removed")]
    InvalidResourceId,
    #[error("The returned resource already existed in storage.")]
    ResourceAlreadyReturned,
}
