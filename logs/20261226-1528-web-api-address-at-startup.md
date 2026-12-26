# The web app reads the API address when it starts

- Set `API_URL` in the web app's environment. Changing it needs a restart, not a new build.
- Before, the address was fixed when the image was built. A build without it called `localhost`, which browsers reported as a CORS error.
- The old build argument `NEXT_PUBLIC_API_URL` still works if `API_URL` isn't set.
