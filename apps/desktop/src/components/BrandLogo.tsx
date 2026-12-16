import fullLogo from "../assets/stillk-logo.png";
import markLogo from "../assets/stillk-mark.png";

type Props = {
  size?: number;
  className?: string;
  alt?: string;
  /** `full` = body mascot; `mark` = head icon for sidebar / compact UI */
  variant?: "full" | "mark";
};

export function BrandLogo({
  size = 32,
  className = "brand-logo",
  alt = "Stillk Lens",
  variant = "full",
}: Props) {
  const src = variant === "mark" ? markLogo : fullLogo;
  return (
    <img
      src={src}
      width={size}
      height={size}
      alt={alt}
      className={className}
      draggable={false}
    />
  );
}
