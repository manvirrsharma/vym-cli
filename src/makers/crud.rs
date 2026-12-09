use super::{Maker, controller::ControllerMaker, service::ServiceMaker, repository::RepositoryMaker, dto::DtoMaker};

pub struct CrudMaker {
    pub name: String,
    pub package: Option<String>,
    pub app: Option<String>,
}

impl Maker for CrudMaker {
    fn validate(&self) -> Result<(), String> {
        ControllerMaker { name: self.name.clone(), package: self.package.clone(), app: self.app.clone() }.validate()?;
        ServiceMaker { name: self.name.clone(), package: self.package.clone(), app: self.app.clone() }.validate()?;
        RepositoryMaker { name: self.name.clone(), package: self.package.clone(), app: self.app.clone() }.validate()?;
        DtoMaker { name: self.name.clone(), package: self.package.clone(), app: self.app.clone() }.validate()?;
        Ok(())
    }

    fn generate(&self) -> Result<(), String> {
        ControllerMaker { name: self.name.clone(), package: self.package.clone(), app: self.app.clone() }.generate()?;
        ServiceMaker { name: self.name.clone(), package: self.package.clone(), app: self.app.clone() }.generate()?;
        RepositoryMaker { name: self.name.clone(), package: self.package.clone(), app: self.app.clone() }.generate()?;
        DtoMaker { name: self.name.clone(), package: self.package.clone(), app: self.app.clone() }.generate()?;
        Ok(())
    }

    fn register(&self) -> Result<(), String> {
        ControllerMaker { name: self.name.clone(), package: self.package.clone(), app: self.app.clone() }.register()?;
        ServiceMaker { name: self.name.clone(), package: self.package.clone(), app: self.app.clone() }.register()?;
        RepositoryMaker { name: self.name.clone(), package: self.package.clone(), app: self.app.clone() }.register()?;
        DtoMaker { name: self.name.clone(), package: self.package.clone(), app: self.app.clone() }.register()?;
        Ok(())
    }

    fn rollback(&self) -> Result<(), String> {
        let _ = ControllerMaker { name: self.name.clone(), package: self.package.clone(), app: self.app.clone() }.rollback();
        let _ = ServiceMaker { name: self.name.clone(), package: self.package.clone(), app: self.app.clone() }.rollback();
        let _ = RepositoryMaker { name: self.name.clone(), package: self.package.clone(), app: self.app.clone() }.rollback();
        let _ = DtoMaker { name: self.name.clone(), package: self.package.clone(), app: self.app.clone() }.rollback();
        Ok(())
    }
}
