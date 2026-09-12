// Android file picker using Capacitor
import { Filesystem } from '@capacitor/filesystem';
import { isCapacitor } from './platform';

export async function pickComicFile(): Promise<File | null> {
  if (!isCapacitor) {
    return null; // Fallback to browser file input
  }

  try {
    // Use Android SAF via Capacitor
    const result = await Filesystem.pickFiles({
      types: ['application/pdf', 'application/x-rar-compressed', 'application/zip', 'application/vnd.rar'],
      multiple: false,
    });

    if (!result.files || result.files.length === 0) {
      return null;
    }

    const pickedFile = result.files[0];
    
    // Read the file data
    const fileData = await Filesystem.readFile({
      path: pickedFile.path!,
    });

    // Convert base64 to blob
    const byteCharacters = atob(fileData.data);
    const byteNumbers = new Array(byteCharacters.length);
    for (let i = 0; i < byteCharacters.length; i++) {
      byteNumbers[i] = byteCharacters.charCodeAt(i);
    }
    const byteArray = new Uint8Array(byteNumbers);
    const blob = new Blob([byteArray]);

    // Create a File object
    return new File([blob], pickedFile.name || 'comic', {
      type: pickedFile.mimeType || 'application/octet-stream',
    });
  } catch (error) {
    console.error('File picker error:', error);
    return null;
  }
}
