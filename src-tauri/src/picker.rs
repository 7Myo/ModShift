use std::path::PathBuf;

#[tauri::command]
pub async fn pick_sources(window: tauri::Window) -> Result<Vec<PathBuf>, String> {
    #[cfg(windows)]
    {
        let owner = window.hwnd().map_err(|e| e.to_string())?.0 as isize;
        return tauri::async_runtime::spawn_blocking(move || native::pick(owner))
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string());
    }
    #[cfg(not(windows))]
    {
        use tauri_plugin_dialog::DialogExt;
        Ok(window
            .dialog()
            .file()
            .blocking_pick_files()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|p| p.into_path().ok())
            .collect())
    }
}

#[cfg(windows)]
mod native {
    use super::*;
    use std::sync::{Arc, Mutex};
    use windows::{
        core::*,
        Win32::{Foundation::HWND, System::Com::*, UI::Shell::*},
    };

    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe { CoUninitialize() }
        }
    }

    unsafe fn paths(items: &IShellItemArray) -> windows::core::Result<Vec<PathBuf>> {
        let mut result = Vec::new();
        for n in 0..items.GetCount()? {
            let item = items.GetItemAt(n)?;
            let raw = item.GetDisplayName(SIGDN_FILESYSPATH)?;
            let text = raw.to_string();
            CoTaskMemFree(Some(raw.0.cast()));
            result.push(PathBuf::from(text?));
        }
        Ok(result)
    }

    #[implement(IFileDialogEvents, IFileDialogControlEvents)]
    struct Events {
        selected: Arc<Mutex<Vec<PathBuf>>>,
    }

    impl IFileDialogEvents_Impl for Events_Impl {
        fn OnFileOk(&self, _: Ref<IFileDialog>) -> windows::core::Result<()> {
            Ok(())
        }
        fn OnFolderChanging(
            &self,
            _: Ref<IFileDialog>,
            _: Ref<IShellItem>,
        ) -> windows::core::Result<()> {
            Ok(())
        }
        fn OnFolderChange(&self, _: Ref<IFileDialog>) -> windows::core::Result<()> {
            Ok(())
        }
        fn OnSelectionChange(&self, _: Ref<IFileDialog>) -> windows::core::Result<()> {
            Ok(())
        }
        fn OnShareViolation(
            &self,
            _: Ref<IFileDialog>,
            _: Ref<IShellItem>,
        ) -> windows::core::Result<FDE_SHAREVIOLATION_RESPONSE> {
            Ok(FDESVR_DEFAULT)
        }
        fn OnTypeChange(&self, _: Ref<IFileDialog>) -> windows::core::Result<()> {
            Ok(())
        }
        fn OnOverwrite(
            &self,
            _: Ref<IFileDialog>,
            _: Ref<IShellItem>,
        ) -> windows::core::Result<FDE_OVERWRITE_RESPONSE> {
            Ok(FDEOR_DEFAULT)
        }
    }
    impl IFileDialogControlEvents_Impl for Events_Impl {
        fn OnItemSelected(
            &self,
            _: Ref<IFileDialogCustomize>,
            _: u32,
            _: u32,
        ) -> windows::core::Result<()> {
            Ok(())
        }
        fn OnButtonClicked(
            &self,
            control: Ref<IFileDialogCustomize>,
            id: u32,
        ) -> windows::core::Result<()> {
            if id == 100 {
                unsafe {
                    let dialog: IFileOpenDialog = control.ok()?.cast()?;
                    let selected = paths(&dialog.GetSelectedItems()?)?;
                    if !selected.is_empty() {
                        *self.selected.lock().unwrap() = selected;
                        dialog.Close(HRESULT(0))?;
                    }
                }
            }
            Ok(())
        }
        fn OnCheckButtonToggled(
            &self,
            _: Ref<IFileDialogCustomize>,
            _: u32,
            _: BOOL,
        ) -> windows::core::Result<()> {
            Ok(())
        }
        fn OnControlActivating(
            &self,
            _: Ref<IFileDialogCustomize>,
            _: u32,
        ) -> windows::core::Result<()> {
            Ok(())
        }
    }

    pub fn pick(owner: isize) -> windows::core::Result<Vec<PathBuf>> {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let _apartment = Apartment;
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            dialog.SetOptions(
                dialog.GetOptions()? | FOS_ALLOWMULTISELECT | FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR,
            )?;
            dialog.SetTitle(w!("Choisir des fichiers et des dossiers"))?;
            let custom: IFileDialogCustomize = dialog.cast()?;
            custom.AddPushButton(100, w!("Ajouter la sélection"))?;
            custom.MakeProminent(100)?;
            let selected = Arc::new(Mutex::new(Vec::new()));
            let events: IFileDialogEvents = Events {
                selected: selected.clone(),
            }
            .into();
            let cookie = dialog.Advise(&events)?;
            let shown = dialog.Show(Some(HWND(owner as *mut _)));
            dialog.Unadvise(cookie)?;
            if let Err(error) = shown {
                if error.code() == HRESULT::from_win32(1223) {
                    return Ok(Vec::new());
                }
                return Err(error);
            }
            let selected = selected.lock().unwrap().clone();
            if !selected.is_empty() {
                return Ok(selected);
            }
            paths(&dialog.GetResults()?)
        }
    }
}
