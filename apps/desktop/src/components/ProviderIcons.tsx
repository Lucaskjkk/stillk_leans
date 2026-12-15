import type { AuthProvider, RemoteRepo } from "../lib/types";

type IconProps = {
  size?: number;
  className?: string;
};

export function GoogleIcon({ size = 20, className }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      className={className}
      aria-hidden
    >
      <path
        fill="#4285F4"
        d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92a5.06 5.06 0 0 1-2.2 3.32v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.1z"
      />
      <path
        fill="#34A853"
        d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z"
      />
      <path
        fill="#FBBC05"
        d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.07H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.93l2.85-2.22.81-.62z"
      />
      <path
        fill="#EA4335"
        d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.07l3.66 2.84c.87-2.6 3.3-4.53 6.16-4.53z"
      />
    </svg>
  );
}

export function GitHubIcon({ size = 20, className }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="currentColor"
      className={className}
      aria-hidden
    >
      <path d="M12 1.5C6.2 1.5 1.5 6.2 1.5 12c0 4.6 3 8.5 7.2 9.9.5.1.7-.2.7-.5v-1.8c-2.9.6-3.5-1.2-3.5-1.2-.5-1.1-1.1-1.4-1.1-1.4-.9-.6.1-.6.1-.6 1 .1 1.5 1 1.5 1 .9 1.5 2.4 1.1 3 .8.1-.7.4-1.1.6-1.3-2.3-.3-4.8-1.2-4.8-5.2 0-1.1.4-2.1 1.1-2.8-.1-.3-.5-1.4.1-2.9 0 0 .9-.3 2.9 1.1.9-.2 1.8-.4 2.7-.4s1.8.1 2.7.4c2-1.4 2.9-1.1 2.9-1.1.6 1.5.2 2.6.1 2.9.7.7 1.1 1.7 1.1 2.8 0 4-2.4 4.9-4.8 5.2.4.3.7.9.7 1.9v2.8c0 .3.2.6.7.5 4.2-1.4 7.2-5.3 7.2-9.9 0-5.8-4.7-10.5-10.5-10.5z" />
    </svg>
  );
}

export function BitbucketIcon({ size = 20, className }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      className={className}
      aria-hidden
    >
      <path
        fill="#2684FF"
        d="M2.1 3.2a.7.7 0 0 0-.7.8l2.7 16.2c.1.5.5.8 1 .8h14.4c.4 0 .7-.3.8-.6L22.6 4a.7.7 0 0 0-.7-.8H2.1zm12.6 11.4h-5.3l-1.4-7.4h8.1l-1.4 7.4z"
      />
    </svg>
  );
}

export function AtlassianIcon({ size = 20, className }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      className={className}
      aria-hidden
    >
      <path
        fill="#2684FF"
        d="M12.3 3.1c-.4-.5-1.1-.5-1.5 0L2.2 15.4c-.5.6-.1 1.5.7 1.5h5.8c.4 0 .8-.2 1-.6l2.6-4.1 2.6 4.1c.2.4.6.6 1 .6h5.8c.8 0 1.2-.9.7-1.5L12.3 3.1z"
      />
    </svg>
  );
}

export function GitLabIcon({ size = 20, className }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      className={className}
      aria-hidden
    >
      <path fill="#E24329" d="M12 21.2 16.4 8H7.6L12 21.2z" />
      <path
        fill="#FC6D26"
        d="m12 21.2 4.4-13.2h4.1c.4 0 .6.4.5.7L16.4 21.2 12 21.2z"
      />
      <path
        fill="#FCA326"
        d="M2.9 8.7c-.1-.3.1-.7.5-.7h4.1L3.4 15.9 2.9 8.7z"
      />
      <path
        fill="#FC6D26"
        d="m12 21.2-4.4-13.2H3.5c-.4 0-.6.4-.5.7L7.6 21.2 12 21.2z"
      />
      <path
        fill="#FCA326"
        d="M21.1 8.7c.1-.3-.1-.7-.5-.7h-4.1l4.1 7.9.5-7.2z"
      />
    </svg>
  );
}

export function ProviderIcon({
  provider,
  size = 20,
  className,
}: {
  provider: AuthProvider | RemoteRepo["provider"];
  size?: number;
  className?: string;
}) {
  switch (provider) {
    case "google":
      return <GoogleIcon size={size} className={className} />;
    case "github":
      return <GitHubIcon size={size} className={className} />;
    case "bitbucket":
      return <BitbucketIcon size={size} className={className} />;
    case "atlassian":
      return <AtlassianIcon size={size} className={className} />;
    case "gitlab":
      return <GitLabIcon size={size} className={className} />;
    default:
      return null;
  }
}

export function providerHost(provider: AuthProvider): string {
  switch (provider) {
    case "google":
      return "accounts.google.com";
    case "github":
      return "github.com/login";
    case "bitbucket":
      return "bitbucket.org/account/signin";
    case "atlassian":
      return "id.atlassian.com";
    case "gitlab":
      return "gitlab.com/users/sign_in";
  }
}
