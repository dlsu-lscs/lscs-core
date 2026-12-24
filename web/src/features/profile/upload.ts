import { request } from '@/lib/api';
import { resizeImage } from '@/lib/image-utils';

export async function uploadPhoto(file: File) {
  const photo = await resizeImage(file);
  // Resizing always makes a JPEG.
  const contentType = 'image/jpeg';
  const { upload_url, object_key } = await request<{ upload_url: string; object_key: string }>(
    'POST',
    '/upload/profile-image',
    { content_type: contentType },
  );
  const upload = await fetch(upload_url, {
    method: 'PUT',
    body: photo,
    headers: { 'content-type': contentType },
  });
  if (!upload.ok) throw new Error(`Photo upload failed: ${upload.status}`);
  await request('POST', '/upload/profile-image/complete', { object_key });
}

export const deletePhoto = () => request('DELETE', '/upload/profile-image');
