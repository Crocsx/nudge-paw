# Using your own Google client

Most people can just choose _Sign in with Google_. You need your own client when
your company only allows its own apps, or when you build Nudge Paw yourself.

## 1. Create the client

1. Open the [Google Cloud console](https://console.cloud.google.com), with your
   work account if that is the calendar you want, and create a project.
2. Enable the **Google Calendar API**.
3. Set up the OAuth consent screen and choose who can use it:

   | Audience                 | Choose it when                                                                   | Good to know                                                                             |
   | ------------------------ | -------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
   | **Internal**             | You have a Google Workspace account and can create projects in your organization | Works for everyone in the organization. No verification                                  |
   | **Personal**             | Only you will use it                                                             | Only works for the account that created it, and cannot be changed later. No verification |
   | **External, production** | You need several accounts from different places                                  | Shows an "unverified app" warning, for up to 100 users                                   |
   | **External, testing**    | You are only trying it out                                                       | Add yourself as a test user. Google ends the sign-in every 7 days                        |

4. Create an OAuth client ID of type **Desktop app**.

## 2. Sign in

In Nudge Paw's settings, open _Use your own Google client_ (_Sign in with Google_
in a build without a client), enter the client ID and
secret, and finish in your browser. Keep the calendar permission ticked.

Every calendar ticked in Google Calendar's sidebar is included.

## If it does not work

- **Google says your administrator blocked the app**: your company restricts
  which apps can read calendars. Ask your Workspace administrator to trust the
  client ID.
- **You are signed out every week**: the consent screen is still _External_ and
  in _Testing_. Pick another audience from the table.
