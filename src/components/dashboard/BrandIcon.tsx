import { Globe } from 'lucide-react';
import { popularServices } from '../../data/serviceDictionary';
import { useTheme } from '../../context/ThemeContext';
import { readableBrandColor } from '../../utils/color';

interface BrandIconProps {
  name: string;
  className?: string;
  useBrandColor?: boolean;
}

export default function BrandIcon({
  name,
  className = 'w-5 h-5',
  useBrandColor = false,
}: BrandIconProps) {
  const { isDark } = useTheme();
  // 1. Try to find the exact service by name (case-insensitive)
  const service = popularServices.find((s) => s.name.toLowerCase() === name.toLowerCase());

  // 2. If found and it has an icon mapped, render it!
  if (service && service.icon) {
    const IconComponent = service.icon;
    const color =
      useBrandColor && service.brandColor
        ? readableBrandColor(service.brandColor, isDark)
        : undefined;

    return (
      <IconComponent
        className={className}
        style={color ? { color } : undefined}
        aria-hidden="true"
      />
    );
  }

  // 3. Fallback: If it's a custom website we don't know, use the generic Globe
  return <Globe className={className} aria-hidden="true" />;
}
