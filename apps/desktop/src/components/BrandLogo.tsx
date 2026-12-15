import logo from "../assets/stillk-logo.png";

type Props = {
  size?: number;
  className?: string;
  alt?: string;
};

export function BrandLogo({
  size = 32,
  className = "brand-logo",
  alt = "Stillk Lens",
}: Props) {
  return (
    <img
      src={logo}
      width={size}
      height={size}
      alt={alt}
      className={className}
      draggable={false}
    />
  );
}
