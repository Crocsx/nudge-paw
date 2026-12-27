# Using your own Microsoft client

Most people can just choose _Sign in with Microsoft_. You need your own client when
your company only allows its own apps, or when you build Nudge Paw yourself.

## 1. Create the client

1. Open [App registrations](https://entra.microsoft.com/#view/Microsoft_AAD_RegisteredApps/ApplicationsListBlade)
   in the Microsoft Entra admin center and choose _New registration_. Some companies
   only let administrators do this.
2. Choose who can use it:

   | Supported accounts                         | Choose it when                        | Tenant ID in Nudge Paw |
   | ------------------------------------------ | ------------------------------------- | ---------------------- |
   | **Only this organization**                 | It is for your company                | Needed                 |
   | **Any organization and personal accounts** | It is for everyone, such as a release | Leave empty            |

3. Under _Authentication_, add the platform **Mobile and desktop applications** with
   the redirect URI `http://localhost`, exactly like that. Then turn on _Allow public
   client flows_.
4. Under _API permissions_, add the **delegated** Microsoft Graph permission
   `Calendars.Read`.

There is no secret to create.

## 2. Sign in

In Nudge Paw's settings, open _Use your own Microsoft client_ (_Sign in with
Microsoft_ in a build without a client). Enter the _Application (client) ID_ from the
app's overview page, and the _Directory (tenant) ID_ if the table asks for it, then
finish in your browser.

## If it does not work

- **Microsoft says you cannot create applications outside of a directory**: a
  personal account has no directory of its own. Sign up for
  [Azure](https://azure.microsoft.com/free) with it, which creates one, then
  register the app there.
- **Microsoft says it needs admin approval**: your company decides which apps can
  read calendars. Ask your administrator to grant consent for the app.
- **Microsoft says the redirect URI does not match**: check that it is
  `http://localhost`, under _Mobile and desktop applications_ and not _Web_.
- **Microsoft says the app is not multi-tenant**: enter the tenant ID.
