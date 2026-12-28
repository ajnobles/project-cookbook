// The app's name, read when the client is built from productName in tauri.conf.json, the one place
// it's set (Tauri also uses it for the installed app and the installer). Only this value is
// bundled, not the rest of the file.
import { productName } from "../src-tauri/tauri.conf.json";

/** The app's name, e.g. for the header and the page title. */
export const APP_NAME: string = productName;
